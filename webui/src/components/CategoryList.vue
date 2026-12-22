<script setup>
// 各规则分类的处理方式。game 为 true 时用于游戏场景，可沿用日常场景的设置
import Pick from './Pick.vue';
import SliderRow from './SliderRow.vue';
import { ask } from '../overlay.js';
import { CAT_ICONS, signed } from '../labels.js';
import { state } from '../store.js';

const { map, game } = defineProps({ map: { type: Object, required: true }, game: Boolean });

const MODES = [
  ['keep', '保持官方', '使用官方规则，不做修改'],
  ['first', '仅留首档', '保留最轻的一档，移除逐级限制'],
  ['defer', '推迟', '合并为一档，到指定温度才开始限制'],
  ['offset', '偏移', '整体推迟或提前触发温度'],
  ['curve', '替换曲线', '改用内置限流曲线'],
  ['disable', '移除', '移除该类全部规则'],
];
const CURVES = {
  charge: [['standard', '标准', '37°C 起逐级限流'], ['gentle', '温和', '限流更多，发热更低'], ['game', '游戏', '边玩边充时持续轻度限流']],
  wireless: [['wireless', '无线充电', '37°C 起逐级限流']],
};
const SAFETY = ['charge', 'warn'];
const STARTS = [[0, '不设置'], ...[34, 36, 38, 40, 42, 44, 46].map((t) => [t, `${t}°C`])];
const DEFERS = [15, 40, 42, 44, 46, 48, 50, 52, 55, 60].map((t) => [t, t === 15 ? '始终限制' : `${t}°C`]);

const modeOf = (id) => map[id]?.mode ?? (game ? 'inherit' : 'keep');
const modes = (id) => [...(game ? [['inherit', '沿用日常', '使用日常场景的设置']] : []), ...MODES.filter(([m]) => m !== 'curve' || CURVES[id])];
/** 已保存的数值可能不在预设中，补入选项避免显示为空 */
const withValue = (list, v) => (v == null || list.some(([x]) => x === v) ? list : [...list, [v, `${v}°C`]].sort((a, b) => a[0] - b[0]));

async function setMode(c, m) {
  if (m === 'inherit') {
    delete map[c.id];
    return;
  }
  if (m === 'disable' && SAFETY.includes(c.id) && !(await ask({
    title: `移除「${c.name}」规则？`,
    body: '该类规则用于安全保护。移除后高温时将不再限制，可能加速电池老化或导致机身过热。',
    ok: '移除',
    danger: true,
  }))) return;
  const r = { mode: 'keep', offset: 0, start: 0, value: 0, curve: '', ...map[c.id] };
  r.mode = m;
  if (m === 'offset' && !r.offset) r.offset = 3;
  if (m === 'defer' && !r.value) r.value = 60;
  if (m === 'curve' && !CURVES[c.id].some(([k]) => k === r.curve)) r.curve = CURVES[c.id][0][0];
  map[c.id] = r;
}
</script>

<template>
  <div v-for="c in state.info.categories" :key="c.id" class="category">
    <Pick :icon="CAT_ICONS[c.id]" :title="c.name" :summary="c.desc" :options="modes(c.id)" :model-value="modeOf(c.id)" @update:model-value="setMode(c, $event)" />
    <template v-if="modeOf(c.id) === 'offset'">
      <SliderRow v-model="map[c.id].offset" title="触发温度偏移" :min="-10" :max="20" :format="(v) => `${signed(v)}°C`" />
      <Pick v-if="!SAFETY.includes(c.id)" v-model="map[c.id].start" title="起控温度" summary="低于此温度时不限制" :options="withValue(STARTS, map[c.id].start)" />
    </template>
    <Pick v-if="modeOf(c.id) === 'defer'" v-model="map[c.id].value" title="触发温度" :options="withValue(DEFERS, map[c.id].value)" />
    <Pick v-if="modeOf(c.id) === 'curve'" v-model="map[c.id].curve" title="曲线" :options="CURVES[c.id]" />
  </div>
</template>

<script setup>
// 方案编辑器：基础 / 频率 / 场景 / 规则 / 预览
import { reactive, ref, watch } from 'vue';
import SheetPage from '../components/SheetPage.vue';
import Segmented from '../components/Segmented.vue';
import { clone } from '../labels.js';
import { alert, toast } from '../overlay.js';
import { edit, loadScenes, upsert } from '../store.js';
import EditorBasic from './EditorBasic.vue';
import EditorFreq from './EditorFreq.vue';
import EditorPreview from './EditorPreview.vue';
import EditorRules from './EditorRules.vue';
import EditorScenes from './EditorScenes.vue';

const props = defineProps({ profile: { type: Object, required: true }, isNew: Boolean });
const source = clone(props.profile);
for (const k of ['categories', 'game', 'cpuFloor', 'rules', 'scenes']) source[k] ??= {};
const d = reactive(source);

const TABS = { basic: EditorBasic, freq: EditorFreq, scenes: EditorScenes, rules: EditorRules, preview: EditorPreview };
const tab = ref('basic');
const sheet = ref(null);
watch(tab, () => sheet.value?.scrollToTop());
loadScenes().catch((e) => toast(`读取场景配置失败：${e.message}`));

/** 风险等级：移除 CPU、GPU、充电或高温提示规则为高风险 */
function riskOf(p) {
  const all = [...Object.entries(p.categories), ...Object.entries(p.game)];
  const removed = all.filter(([, r]) => r.mode === 'disable').map(([k]) => k);
  if (removed.some((k) => ['cpu', 'gpu', 'charge', 'warn'].includes(k))) return 2;
  if (removed.length || Object.keys(p.cpuFloor).length || all.some(([, r]) => r.mode === 'offset' && r.offset >= 10)) return 1;
  return 0;
}

async function save() {
  const p = clone(d);
  p.name = p.name.trim();
  if (!p.name) {
    await alert('请填写方案名称', '', '好');
    return false;
  }
  // 日常场景的「保持官方」等同于未设置；游戏场景中它表示不沿用日常设置，需保留
  for (const [k, r] of Object.entries(p.categories)) if (r.mode === 'keep') delete p.categories[k];
  p.risk = riskOf(p);
  delete p.builtin;
  return edit((c) => upsert(c.profiles, p), `已保存「${p.name}」`);
}
</script>

<template>
  <SheetPage ref="sheet" :title="isNew ? '新建方案' : '编辑方案'" :value="() => d" :save="save">
    <template #bar>
      <div class="page-tabs"><Segmented v-model="tab" :options="[['basic', '基础'], ['freq', '频率'], ['scenes', '场景'], ['rules', '规则'], ['preview', '预览']]" /></div>
    </template>
    <component :is="TABS[tab]" :draft="d" />
  </SheetPage>
</template>

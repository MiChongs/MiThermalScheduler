<script setup>
import { computed } from 'vue';
import { MiuixIcon, MiuixIconButton } from 'miuix-vue';
import { Edit } from 'miuix-vue/icons';
import Pick from '../components/Pick.vue';
import Section from '../components/Section.vue';
import { openPage } from '../overlay.js';
import { state } from '../store.js';
import SceneTextPage from './SceneTextPage.vue';

const { draft } = defineProps({ draft: { type: Object, required: true } });
const locks = computed(() => {
  const list = state.scenes.map((s) => [s.file, s.label, s.file]);
  if (draft.lock && !list.some(([f]) => f === draft.lock)) list.unshift([draft.lock, draft.lock, '本机没有此场景']);
  return [['', '不锁定', '跟随系统场景'], ...list];
});
const MODES = [['profile', '跟随方案'], ['stock', '保持官方'], ['text', '自定义全文']];
const modeOf = (s) => draft.scenes[s.file]?.mode ?? 'profile';
function setMode(s, m) {
  // 自定义全文在编辑页保存后才写入，取消时保持原设置
  if (m === 'text') openPage(SceneTextPage, { draft, scene: s });
  else if (m === 'profile') delete draft.scenes[s.file];
  else draft.scenes[s.file] = { mode: m, text: '' };
}
</script>

<template>
  <p v-if="!state.scenes" class="placeholder">正在读取场景配置…</p>
  <template v-else>
    <Section hint="锁定后，所有场景均使用所选场景的策略，传感器定义保持不变。">
      <Pick v-model="draft.lock" title="锁定场景" :options="locks" />
    </Section>
    <Section title="逐场景设置">
      <div v-for="s in state.scenes" :key="s.file" class="scene-row">
        <Pick :title="s.label" :summary="s.file" :options="MODES" :model-value="modeOf(s)" @update:model-value="setMode(s, $event)" />
        <MiuixIconButton v-if="modeOf(s) === 'text'" :aria-label="`编辑「${s.label}」全文`" @click="openPage(SceneTextPage, { draft, scene: s })"><MiuixIcon :icon="Edit" :size="20" /></MiuixIconButton>
      </div>
    </Section>
  </template>
</template>

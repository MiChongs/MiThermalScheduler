<script setup>
import { computed, ref } from 'vue';
import { MiuixArrowPreference } from 'miuix-vue';
import Badge from '../components/Badge.vue';
import Glyph from '../components/Glyph.vue';
import Pick from '../components/Pick.vue';
import Section from '../components/Section.vue';
import { CAT_ICONS, PROTECTED } from '../labels.js';
import { openPage } from '../overlay.js';
import { ruleSummary } from '../rules.js';
import { state } from '../store.js';
import RulePage from './RulePage.vue';

const { draft } = defineProps({ draft: { type: Object, required: true } });
const file = ref('*');
const options = computed(() => [['*', '所有场景', '以日常场景为模板'], ...state.scenes.map((s) => [s.file, s.label, s.file])]);
const secs = computed(() => {
  const name = file.value === '*' ? state.info.normalScene : file.value;
  return (state.scenes.find((s) => s.file === name)?.sections ?? []).filter((s) => !PROTECTED.includes(s.category));
});
const names = computed(() => Object.fromEntries(state.info.categories.map((c) => [c.id, c.name])));

const find = (f, sec) => draft.rules[`${f}#${sec.base}`] ?? draft.rules[`${f}#${sec.name}`];
function mark(sec) {
  const own = find(file.value, sec);
  if (own) return own.disabled ? { text: '已停用', tone: 'danger' } : { text: '已微调', tone: 'accent' };
  return file.value !== '*' && find('*', sec) ? { text: '继承' } : null;
}
</script>

<template>
  <p v-if="!state.scenes" class="placeholder">正在读取场景配置…</p>
  <template v-else>
    <Section hint="可逐条修改规则的触发温度、解除温度与目标值，或停用规则。选择「所有场景」时，修改作用于各场景中的同名规则。">
      <Pick v-model="file" title="场景" :options="options" />
    </Section>
    <Section v-if="secs.length" title="规则">
      <MiuixArrowPreference v-for="sec in secs" :key="sec.name" :title="sec.name" :summary="`${names[sec.category] ?? sec.category}：${ruleSummary(sec)}`" class="mono-title" @click="openPage(RulePage, { draft, file, sec })">
        <template #start><span class="row-icon"><Glyph :name="CAT_ICONS[sec.category]" :size="22" /></span></template>
        <template #end><Badge v-if="mark(sec)" :tone="mark(sec).tone">{{ mark(sec).text }}</Badge></template>
      </MiuixArrowPreference>
    </Section>
    <p v-else class="placeholder">该场景没有可调整的规则</p>
  </template>
</template>

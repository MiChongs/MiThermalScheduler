<script setup>
import { reactive } from 'vue';
import { MiuixRadioButtonPreference } from 'miuix-vue';
import Glyph from '../components/Glyph.vue';
import ProfileChoice from '../components/ProfileChoice.vue';
import Section from '../components/Section.vue';
import SheetPage from '../components/SheetPage.vue';
import SliderRow from '../components/SliderRow.vue';
import { TRIGGERS, clone, uid } from '../labels.js';
import { edit, profiles, state, upsert } from '../store.js';

const props = defineProps({ rule: { type: Object, default: null } });
const r = reactive(props.rule ?? { id: uid('r'), enabled: true, kind: 'charging', packages: [], value: 20, profile: 'balanced' });
const g = state.cfg.guard;
// 高温规则须先于过热保护触发
const maxTemp = g.enabled ? Math.min(55, g.trip - 1) : 55;

function setKind(k) {
  r.kind = k;
  if (k === 'batteryBelow' && !(r.value >= 5 && r.value <= 80)) r.value = 20;
  if (k === 'tempAbove' && !(r.value >= 35 && r.value <= maxTemp)) r.value = Math.min(45, maxTemp);
}
if (props.rule) setKind(r.kind);
else setKind('charging');

const save = () => edit((c) => {
  upsert(c.rules, clone(r));
  c.automation = true;
}, '规则已保存');
</script>

<template>
  <SheetPage :title="rule ? '编辑场景规则' : '添加场景规则'" :value="() => r" :save="save">
    <Section title="条件">
      <MiuixRadioButtonPreference v-for="(t, k) in TRIGGERS" :key="k" location="end" :title="t.name" :summary="t.desc" :model-value="r.kind === k" @select="setKind(k)">
        <template #start><span class="row-icon"><Glyph :name="t.icon" :size="22" /></span></template>
      </MiuixRadioButtonPreference>
      <SliderRow v-if="r.kind === 'batteryBelow'" v-model="r.value" title="电量低于" :min="5" :max="80" :step="5" :format="(v) => `${v}%`" />
      <SliderRow v-if="r.kind === 'tempAbove'" v-model="r.value" title="温控传感器达到" :min="35" :max="maxTemp" :format="(v) => `${v}°C`" />
    </Section>
    <Section title="切换到方案"><ProfileChoice v-model="r.profile" :options="profiles" /></Section>
  </SheetPage>
</template>

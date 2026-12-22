<script setup>
// 以值（而非序号）绑定的下拉选择；options 为 [值, 文字, 说明?]
import { computed } from 'vue';
import { MiuixDropdownPreference, MiuixSpinnerPreference } from 'miuix-vue';
import Glyph from './Glyph.vue';

const props = defineProps({
  modelValue: { type: [String, Number, null], default: null },
  title: { type: String, default: '' },
  summary: { type: String, default: undefined },
  options: { type: Array, required: true },
  icon: { type: String, default: '' },
  disabled: Boolean,
});
const emit = defineEmits(['update:modelValue']);

const rich = computed(() => props.options.some((o) => o[2]));
const items = computed(() => props.options.map(([, text, summary]) => (summary ? { text, summary } : { text })));
const index = computed(() => props.options.findIndex(([v]) => v === props.modelValue));
function pick(i) {
  const v = props.options[i][0];
  if (v !== props.modelValue) emit('update:modelValue', v);
}
</script>

<template>
  <div class="pick" :class="{ 'has-icon': icon }">
  <span v-if="icon" class="row-icon"><Glyph :name="icon" :size="22" /></span>
  <component
    :is="rich ? MiuixSpinnerPreference : MiuixDropdownPreference"
    :model-value="index"
    :title="title"
    :summary="summary"
    :items="items"
    :disabled="disabled"
    @update:model-value="pick"
  />
  </div>
</template>

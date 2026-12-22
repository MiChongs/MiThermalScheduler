<script setup>
import { computed } from 'vue';
import { MiuixTabRow } from 'miuix-vue';

const props = defineProps({ modelValue: { type: [String, Number], required: true }, options: { type: Array, required: true } });
const emit = defineEmits(['update:modelValue']);
const index = computed(() => props.options.findIndex(([v]) => v === props.modelValue));
</script>

<template>
  <MiuixTabRow
    class="segmented"
    contour
    :model-value="index"
    :tabs="options.map((o) => o[1])"
    @update:model-value="emit('update:modelValue', options[$event][0])"
  />
</template>

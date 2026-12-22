<script setup>
import { MiuixSwitchPreference } from 'miuix-vue';
import Glyph from './Glyph.vue';

defineProps({ modelValue: Boolean, title: { type: String, required: true }, summary: { type: String, default: undefined }, icon: { type: String, default: '' }, disabled: Boolean, tone: { type: String, default: '' } });
defineEmits(['update:modelValue']);
</script>

<template>
  <MiuixSwitchPreference
    :model-value="modelValue"
    :title="title"
    :summary="summary"
    :disabled="disabled"
    @update:model-value="$emit('update:modelValue', $event)"
  >
    <template v-if="icon" #start>
      <span class="row-icon" :class="tone"><Glyph :name="icon" :size="22" /></span>
    </template>
  </MiuixSwitchPreference>
</template>

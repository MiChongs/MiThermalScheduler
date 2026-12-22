<script setup>
import { MiuixRadioButtonPreference } from 'miuix-vue';

defineProps({ modelValue: { type: String, default: '' }, options: { type: Array, required: true } });
defineEmits(['update:modelValue']);
</script>

<template>
  <MiuixRadioButtonPreference
    v-for="p in options"
    :key="p.id"
    location="end"
    :title="p.name"
    :summary="p.desc || undefined"
    :model-value="modelValue === p.id"
    @select="$emit('update:modelValue', p.id)"
  />
</template>

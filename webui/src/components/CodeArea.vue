<script setup>
defineProps({ modelValue: { type: String, default: '' }, readonly: Boolean, placeholder: { type: String, default: '' }, label: { type: String, default: '配置内容' } });
defineEmits(['update:modelValue']);
</script>

<template>
  <textarea
    class="code"
    spellcheck="false"
    autocapitalize="off"
    wrap="off"
    :aria-label="label"
    :value="modelValue"
    :readonly="readonly"
    :placeholder="placeholder"
    @input="$emit('update:modelValue', $event.target.value)"
  />
</template>

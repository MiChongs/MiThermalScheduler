<script setup>
// 带图标的列表行，标题后可附标记
import { MiuixBasicComponent, MiuixText } from 'miuix-vue';
import Glyph from './Glyph.vue';

defineProps({
  icon: { type: String, default: '' },
  letter: { type: String, default: '' },
  title: { type: String, default: '' },
  summary: { type: String, default: '' },
  mono: Boolean,
  clickable: Boolean,
  tone: { type: String, default: '' },
});
defineEmits(['click']);
</script>

<template>
  <MiuixBasicComponent :clickable="clickable" @click="$emit('click', $event)">
    <template v-if="icon || letter" #start>
      <span class="row-icon" :class="tone"><Glyph v-if="icon" :name="icon" :size="22" /><template v-else>{{ letter }}</template></span>
    </template>
    <div class="row-title" :class="{ mono }">
      <MiuixText type="headline1" weight="medium">{{ title }}</MiuixText>
      <slot name="tags" />
    </div>
    <MiuixText v-if="summary" type="body2" color="var(--m-color-on-surface-variant-summary)">{{ summary }}</MiuixText>
    <slot name="sub" />
    <template v-if="$slots.end" #end><slot name="end" /></template>
    <template v-if="$slots.bottom" #bottom><slot name="bottom" /></template>
  </MiuixBasicComponent>
</template>

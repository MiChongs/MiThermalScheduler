<script setup>
import { MiuixCard, MiuixSmallTitle } from 'miuix-vue';

defineProps({
  title: { type: String, default: '' },
  hint: { type: String, default: '' },
  /** 不自动包裹卡片 */
  plain: Boolean,
});
</script>

<template>
  <section class="section">
    <div v-if="title" class="section-head">
      <MiuixSmallTitle :text="title" />
      <slot name="extra" />
    </div>
    <slot v-if="plain" />
    <MiuixCard v-else><slot /></MiuixCard>
    <p v-if="hint || $slots.hint" class="hint"><slot name="hint">{{ hint }}</slot></p>
  </section>
</template>

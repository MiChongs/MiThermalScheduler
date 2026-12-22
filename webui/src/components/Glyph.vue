<script setup>
import GLYPHS from 'virtual:glyphs';

defineProps({ name: { type: String, default: 'tune' }, size: { type: Number, default: 24 } });
</script>

<template>
  <svg class="glyph" :width="size" :height="size" viewBox="0 -960 960 960" fill="currentColor" aria-hidden="true">
    <path :d="GLYPHS[name] ?? GLYPHS.tune" />
  </svg>
</template>

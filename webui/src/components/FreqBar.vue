<script setup>
import { computed } from 'vue';

const props = defineProps({ name: String, sub: String, cur: Number, max: Number, hw: Number });
const limited = computed(() => props.max < props.hw);
const pct = (v) => (props.hw ? Math.min(100, (v / props.hw) * 100) : 0);
</script>

<template>
  <div class="freq">
    <div class="freq-head">
      <span>{{ name }}<small>{{ sub }}</small></span>
      <span class="freq-num"><b>{{ cur }}</b> MHz</span>
    </div>
    <div class="freq-bar"><i class="cap" :style="{ width: `${pct(max)}%` }" /><i class="cur" :style="{ width: `${Math.min(pct(cur), pct(max))}%` }" /></div>
    <div class="freq-foot">
      <span :class="{ limited }">{{ limited ? `温控上限 ${max} MHz` : '未受温控限制' }}</span>
      <span>硬件最高 {{ hw }} MHz</span>
    </div>
  </div>
</template>

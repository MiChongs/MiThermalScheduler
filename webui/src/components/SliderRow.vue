<script setup>
// 带标题与数值的滑块。拖动中只更新显示，松手后提交；触摸转为页面滚动时还原
import { ref, watch } from 'vue';
import { MiuixSlider } from 'miuix-vue';

const props = defineProps({
  modelValue: { type: Number, required: true },
  title: { type: String, required: true },
  min: { type: Number, required: true },
  max: { type: Number, required: true },
  step: { type: Number, default: 1 },
  format: { type: Function, default: String },
});
const emit = defineEmits(['update:modelValue']);

const live = ref(props.modelValue);
let cancelled = false;
watch(() => props.modelValue, (v) => { live.value = v; });

function commit() {
  if (cancelled) live.value = props.modelValue;
  else if (live.value !== props.modelValue) emit('update:modelValue', live.value);
  cancelled = false;
}
function nudge(d) {
  live.value = Math.min(props.max, Math.max(props.min, live.value + d * props.step));
  commit();
}
</script>

<template>
  <div class="slider-row">
    <div class="slider-head"><span>{{ title }}</span><b>{{ format(live) }}</b></div>
    <MiuixSlider
      :model-value="live"
      :min="min"
      :max="max"
      :step="step"
      :aria-label="title"
      :aria-valuetext="format(live)"
      @pointercancel.capture="cancelled = true"
      @keydown.left.prevent="nudge(-1)"
      @keydown.down.prevent="nudge(-1)"
      @keydown.right.prevent="nudge(1)"
      @keydown.up.prevent="nudge(1)"
      @update:model-value="live = Math.round($event * 100) / 100"
      @change-end="commit"
    />
  </div>
</template>

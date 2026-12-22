<script setup>
import { provide } from 'vue';
import { closePage, requestClose } from '../overlay.js';

const { entry } = defineProps({ entry: { type: Object, required: true } });
provide('page', {
  /** 直接关闭 */
  close: () => closePage(entry),
  /** 按返回处理，受 guard 约束 */
  back: () => requestClose(entry),
  /** 设置关闭前的确认；返回 false 时保持打开 */
  guard: (fn) => { entry.guard = fn; },
});
</script>

<template>
  <div class="stack-page"><component :is="entry.comp" v-bind="entry.props" /></div>
</template>

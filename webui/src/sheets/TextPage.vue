<script setup>
// 只读文本
import { inject } from 'vue';
import { MiuixIcon, MiuixIconButton } from 'miuix-vue';
import { Copy } from 'miuix-vue/icons';
import CodeArea from '../components/CodeArea.vue';
import Page from '../components/Page.vue';
import { toast } from '../overlay.js';

const props = defineProps({ title: { type: String, required: true }, hint: { type: String, default: '' }, text: { type: String, required: true } });
const page = inject('page');

async function copy() {
  try {
    await navigator.clipboard.writeText(props.text);
    toast('已复制');
  } catch {
    toast('复制失败，请长按文本手动复制');
  }
}
</script>

<template>
  <Page :title="title" nav="back" @back="page.back()">
    <template #actions><MiuixIconButton aria-label="复制" @click="copy"><MiuixIcon :icon="Copy" /></MiuixIconButton></template>
    <p v-if="hint" class="hint">{{ hint }}</p>
    <CodeArea :model-value="text" :label="title" readonly />
  </Page>
</template>

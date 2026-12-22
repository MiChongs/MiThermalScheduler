<script setup>
// 编辑类二级页面：左上关闭、右上保存，内容有修改时关闭前确认
import { inject, ref } from 'vue';
import { MiuixIcon, MiuixIconButton } from 'miuix-vue';
import { Ok } from 'miuix-vue/icons';
import Page from './Page.vue';
import { ask } from '../overlay.js';

const props = defineProps({
  title: { type: String, required: true },
  /** 返回需要比较的数据；与打开时不同即视为有修改 */
  value: { type: Function, required: true },
  /** 返回 false 时保持打开 */
  save: { type: Function, required: true },
  saveLabel: { type: String, default: '保存' },
});

const page = inject('page');
const initial = JSON.stringify(props.value());
const saving = ref(false);
page.guard(async () => {
  if (saving.value) return false;
  return JSON.stringify(props.value()) === initial || ask({ title: '放弃修改？', body: '尚未保存的内容将丢失。', ok: '放弃', cancel: '继续编辑', danger: true });
});

async function submit() {
  if (saving.value) return;
  saving.value = true;
  try {
    if ((await props.save()) !== false) page.close();
  } finally {
    saving.value = false;
  }
}

const inner = ref(null);
defineExpose({ scrollToTop: () => inner.value?.scrollToTop() });
</script>

<template>
  <Page ref="inner" :title="title" nav="close" @back="page.back()">
    <template #actions>
      <MiuixIconButton :aria-label="saveLabel" :disabled="saving" @click="submit"><MiuixIcon :icon="Ok" /></MiuixIconButton>
    </template>
    <template v-if="$slots.bar" #bar><slot name="bar" /></template>
    <slot />
  </Page>
</template>

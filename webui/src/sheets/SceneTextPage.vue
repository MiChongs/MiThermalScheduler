<script setup>
import { ref } from 'vue';
import { MiuixButton } from 'miuix-vue';
import CodeArea from '../components/CodeArea.vue';
import SheetPage from '../components/SheetPage.vue';
import { alert } from '../overlay.js';

const props = defineProps({ draft: { type: Object, required: true }, scene: { type: Object, required: true } });
const text = ref(props.draft.scenes[props.scene.file]?.text || props.scene.text);

async function save() {
  if (!/^\s*\[/.test(text.value)) {
    await alert('内容无效', '配置需以 [段名] 开头。', '好');
    return false;
  }
  props.draft.scenes[props.scene.file] = { mode: 'text', text: text.value };
  return true;
}
</script>

<template>
  <SheetPage :title="scene.label" :value="() => text" :save="save">
    <p class="hint">以下内容将完整替换 {{ scene.file }}，保存方案后生效。</p>
    <CodeArea v-model="text" />
    <MiuixButton class="wide" @click="text = scene.text">载入官方配置</MiuixButton>
  </SheetPage>
</template>

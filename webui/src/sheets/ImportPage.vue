<script setup>
import { ref } from 'vue';
import CodeArea from '../components/CodeArea.vue';
import SheetPage from '../components/SheetPage.vue';
import { alert, ask } from '../overlay.js';
import { importConfig } from '../store.js';

const text = ref('');

async function save() {
  let next;
  try {
    next = JSON.parse(text.value);
  } catch {
    await alert('JSON 格式错误', '请粘贴「导出配置」得到的完整内容。', '好');
    return false;
  }
  if (!next || typeof next !== 'object' || Array.isArray(next) || !('active' in next || 'profiles' in next)) {
    await alert('不是有效的配置', '请粘贴「导出配置」得到的完整内容。', '好');
    return false;
  }
  if (!(await ask({ title: '覆盖当前配置？', body: '当前的全部方案、规则与设置将被替换。', ok: '导入', danger: true }))) return false;
  return importConfig(next);
}
</script>

<template>
  <SheetPage title="导入配置" save-label="导入" :value="() => text" :save="save">
    <p class="hint">请粘贴导出的配置。导入后将覆盖当前全部方案、规则与设置。</p>
    <CodeArea v-model="text" placeholder="{ ... }" />
  </SheetPage>
</template>

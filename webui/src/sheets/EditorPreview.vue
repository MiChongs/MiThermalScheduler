<script setup>
import { ref } from 'vue';
import { MiuixArrowPreference, MiuixButton, MiuixProgressIndicator } from 'miuix-vue';
import { previewProfile } from '../api.js';
import Badge from '../components/Badge.vue';
import Section from '../components/Section.vue';
import { alert, openPage } from '../overlay.js';
import TextPage from './TextPage.vue';

const { draft } = defineProps({ draft: { type: Object, required: true } });
const result = ref(null);
const loading = ref(false);

async function generate() {
  loading.value = true;
  try {
    result.value = await previewProfile(draft);
  } catch (e) {
    result.value = null;
    alert('生成失败', e.message);
  }
  loading.value = false;
}
async function view(s) {
  try {
    const r = await previewProfile(draft, s.file);
    openPage(TextPage, { title: s.label, hint: `${s.file}，${r.changed ? '修改后的完整配置' : '与官方一致'}`, text: r.text });
  } catch (e) {
    alert('生成失败', e.message);
  }
}
generate();
</script>

<template>
  <p class="hint">按当前编辑内容（尚未保存）生成各场景的配置，并与官方配置对比。</p>
  <div v-if="loading" class="placeholder"><MiuixProgressIndicator type="infinite" :size="28" /></div>
  <template v-else>
    <Section v-if="result" :title="`${result.changed} / ${result.scenes.length} 个场景将被覆盖`">
      <MiuixArrowPreference v-for="s in result.scenes" :key="s.file" :title="s.label" :summary="s.changed ? `${s.file}，规则段 ${s.before} → ${s.after}` : s.file" @click="view(s)">
        <template #end><Badge :tone="s.changed ? 'accent' : ''">{{ s.changed ? '已修改' : '官方' }}</Badge></template>
      </MiuixArrowPreference>
    </Section>
    <MiuixButton class="wide" @click="generate">重新生成</MiuixButton>
  </template>
</template>

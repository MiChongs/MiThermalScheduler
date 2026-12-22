<script setup>
import { computed, reactive, ref } from 'vue';
import { MiuixCheckboxPreference, MiuixRadioButtonPreference, MiuixSearchBar } from 'miuix-vue';
import ProfileChoice from '../components/ProfileChoice.vue';
import Section from '../components/Section.vue';
import SheetPage from '../components/SheetPage.vue';
import { clone, uid } from '../labels.js';
import { alert } from '../overlay.js';
import { edit, profiles, state, upsert } from '../store.js';

const props = defineProps({ rule: { type: Object, default: null } });
const rates = computed(() => {
  const list = state.info.refreshRates?.length ? [...state.info.refreshRates] : [120, 90, 60];
  // 保留已保存但不在本机列表中的刷新率
  if (r.refresh && !list.includes(r.refresh)) list.unshift(r.refresh);
  return [0, ...list];
});
const r = reactive(props.rule ?? { id: uid('a'), enabled: true, packages: [], profile: 'balanced', refresh: state.info.refreshRates?.[0] ?? 0 });
const options = computed(() => [{ id: '', name: '不切换方案' }, ...profiles.value.filter((p) => p.id !== 'stock' || r.profile === 'stock')]);

const query = ref('');
const searching = ref(false);
// 打开时已选的应用排在最前；勾选过程中不重新排序，避免列表跳动
const first = new Set(r.packages);
const all = computed(() => {
  const known = state.apps ?? [];
  const names = new Set(known.map((a) => a.pkg));
  // 已卸载的应用也保留在列表中，便于取消选择
  const missing = [...first].filter((p) => !names.has(p)).map((pkg) => ({ pkg, label: pkg }));
  return [...missing, ...known].sort((a, b) => Number(first.has(b.pkg)) - Number(first.has(a.pkg)));
});
const shown = computed(() => {
  const q = query.value.trim().toLowerCase();
  return all.value.filter((a) => !q || a.label.toLowerCase().includes(q) || a.pkg.toLowerCase().includes(q)).slice(0, 300);
});
function toggle(pkg, on) {
  r.packages = on ? [...r.packages, pkg] : r.packages.filter((x) => x !== pkg);
}

async function save() {
  if (!r.packages.length) {
    await alert('请至少选择一个应用', '', '好');
    return false;
  }
  if (!r.profile && !r.refresh) {
    await alert('请设置方案或刷新率', '两项至少需要设置一项。', '好');
    return false;
  }
  return edit((c) => { upsert((c.apps ??= []), clone(r)); }, '应用配置已保存');
}
</script>

<template>
  <SheetPage :title="rule ? '编辑应用配置' : '添加应用配置'" :value="() => r" :save="save">
    <Section title="前台时使用的方案"><ProfileChoice v-model="r.profile" :options="options" /></Section>
    <Section title="锁定刷新率" hint="游戏内的帧率选项不应超过此处锁定的刷新率。">
      <MiuixRadioButtonPreference v-for="hz in rates" :key="hz" location="end" :title="hz ? `${hz} Hz` : '不锁定'" :model-value="r.refresh === hz" @select="r.refresh = hz" />
    </Section>
    <Section :title="`应用（已选 ${r.packages.length} 个）`" plain>
      <MiuixSearchBar v-model="query" v-model:expanded="searching" class="search" label="搜索应用名称或包名" cancel-text="取消" />
      <p v-if="!state.apps" class="placeholder">正在读取应用列表…</p>
      <p v-else-if="!shown.length" class="placeholder">没有匹配的应用</p>
      <div v-else class="card">
        <MiuixCheckboxPreference v-for="a in shown" :key="a.pkg" location="end" :title="a.label" :summary="a.pkg" :model-value="r.packages.includes(a.pkg)" @update:model-value="toggle(a.pkg, $event)" />
      </div>
    </Section>
  </SheetPage>
</template>

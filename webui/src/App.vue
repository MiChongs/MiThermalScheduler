<script setup>
import { onMounted, ref, watch } from 'vue';
import { MiuixIcon, MiuixNavigationBar, MiuixProgressIndicator, MiuixSnackbarHost } from 'miuix-vue';
import { GridView, HorizontalSplit, Notes, Settings, Tune } from 'miuix-vue/icons';
import DialogHost from './components/DialogHost.vue';
import Glyph from './components/Glyph.vue';
import StackPage from './components/StackPage.vue';
import AppsPage from './pages/AppsPage.vue';
import HomePage from './pages/HomePage.vue';
import LogsPage from './pages/LogsPage.vue';
import SettingsPage from './pages/SettingsPage.vue';
import ThermalPage from './pages/ThermalPage.vue';
import { busy, initHistory, stack } from './overlay.js';
import { init, setPage, state } from './store.js';

const TABS = [
  { label: '概览', icon: HorizontalSplit, comp: HomePage },
  { label: '温控', icon: Tune, comp: ThermalPage },
  { label: '应用', icon: GridView, comp: AppsPage },
  { label: '日志', icon: Notes, comp: LogsPage },
  { label: '设置', icon: Settings, comp: SettingsPage },
];

// 首次切换到某页时才创建，之后保留以维持滚动位置
const visited = ref(new Set([0]));
watch(() => state.page, (i) => visited.value.add(i));

onMounted(() => {
  initHistory();
  init();
});
</script>

<template>
  <div v-if="state.fatal" class="fatal"><Glyph name="warning" :size="48" /><p>{{ state.fatal }}</p></div>
  <template v-else-if="state.cfg && state.status">
    <div class="shell" :inert="stack.length > 0">
      <main class="shell-body">
        <template v-for="(t, i) in TABS" :key="t.label">
          <component :is="t.comp" v-if="visited.has(i)" v-show="state.page === i" />
        </template>
      </main>
      <MiuixNavigationBar class="shell-nav" :model-value="state.page" :items="TABS" @update:model-value="setPage">
        <template #icon="{ index }"><MiuixIcon :icon="TABS[index].icon" :size="26" /></template>
      </MiuixNavigationBar>
    </div>
    <TransitionGroup name="push">
      <StackPage v-for="(entry, i) in stack" :key="entry.id" :entry="entry" :inert="i < stack.length - 1" />
    </TransitionGroup>
  </template>

  <DialogHost />
  <MiuixSnackbarHost />
  <Transition name="fade">
    <div v-if="busy" class="busy" role="status"><MiuixProgressIndicator type="infinite" :size="28" /><span>{{ busy }}</span></div>
  </Transition>
</template>

<script setup>
import { computed } from 'vue';
import { MiuixButton, MiuixCard, MiuixIcon, MiuixIconButton, MiuixSwitch } from 'miuix-vue';
import { Add, Delete, Refresh } from 'miuix-vue/icons';
import Badge from '../components/Badge.vue';
import Page from '../components/Page.vue';
import Pick from '../components/Pick.vue';
import Row from '../components/Row.vue';
import Section from '../components/Section.vue';
import Segmented from '../components/Segmented.vue';
import SliderRow from '../components/SliderRow.vue';
import SwitchRow from '../components/SwitchRow.vue';
import { clone, clusterName, cpuRange, mhz } from '../labels.js';
import { compareJoyose } from '../joyose.js';
import { ask, openPage } from '../overlay.js';
import AppRulePage from '../sheets/AppRulePage.vue';
import { appLabel, daemon, edit, findProfile, joyoseApply, loadJoyose, state } from '../store.js';

const cfg = computed(() => state.cfg);

// ---------- 应用配置 ----------
function appNames(pkgs) {
  const n = pkgs.map(appLabel);
  return n.length > 3 ? `${n.slice(0, 3).join('、')} 等 ${n.length} 个` : n.join('、');
}
function appSummary(a) {
  const p = a.profile ? `「${findProfile(a.profile)?.name ?? '已删除的方案'}」` : '不切换方案';
  return `${p} · ${a.refresh ? `锁定 ${a.refresh} Hz` : '不锁定刷新率'}`;
}
const isForeground = (a) => daemon.value?.ruleId === a.id || (!!daemon.value?.refreshRate && a.packages.includes(daemon.value.refreshPkg));
async function removeApp(i) {
  if (await ask({ title: '删除这条应用配置？', ok: '删除', danger: true })) edit((c) => { c.apps.splice(i, 1); }, '已删除');
}

// ---------- 刷新率 ----------
const refresh = computed(() => cfg.value.refresh ?? { enabled: true, respectGuard: false });
const setRefresh = (patch) => edit((c) => { c.refresh = { ...refresh.value, ...patch }; });

// ---------- Joyose ----------
const joy = computed(() => cfg.value.joyose ?? { enabled: false, fpsMode: 'relax', fpsOffset: 4, cpuMode: 'raise', cpuFloor: [] });
const st = computed(() => state.joyose);
async function setJoy(patch) {
  await edit((c) => { c.joyose = { ...joy.value, ...patch }; });
  loadJoyose(4000);
}
async function setFps(mode) {
  if (mode === 'off' && !(await ask({ title: '关闭温控限帧？', body: '游戏将不再因温度降低帧率，机身温度会明显升高。请保持过热保护开启。', ok: '关闭', danger: true }))) return;
  setJoy({ fpsMode: mode });
}
function setFloor(i, v) {
  const floor = state.info.clusters.map((c, k) => joy.value.cpuFloor[k] ?? 0);
  floor[i] = v;
  setJoy({ cpuFloor: floor });
}
const floorOptions = (c, i) => {
  const cur = joy.value.cpuFloor[i];
  const list = [...c.freqs].reverse().filter((f) => f >= 1e6 || f === cur);
  // 已保存的频率可能不在本机档位内（如从其他设备导入）
  if (cur && !list.includes(cur)) list.unshift(cur);
  return list.map((f) => [f, `${mhz(f)} MHz`]);
};
const badge = computed(() => {
  const s = st.value;
  if (!s) return { text: '正在读取' };
  if (!s.installed) return { text: '未安装 Joyose' };
  if (s.active) return { text: '已生效', tone: 'accent' };
  if (s.injected) return { text: '等待加载', tone: 'warn' };
  return { text: '官方配置' };
});
const rows = computed(() => (st.value?.installed ? compareJoyose(st.value) : []));
</script>

<template>
  <Page title="应用">
    <Section title="应用配置" plain>
      <MiuixCard v-for="(a, i) in cfg.apps" :key="a.id" :class="{ off: !a.enabled }">
        <Row :letter="appLabel(a.packages[0] ?? '?').slice(0, 1)" :title="appNames(a.packages)" :summary="appSummary(a)" clickable @click="openPage(AppRulePage, { rule: clone(a) })">
          <template #tags><Badge v-if="isForeground(a)" tone="accent">前台</Badge></template>
          <template #end>
            <MiuixIconButton aria-label="删除" @click.stop="removeApp(i)"><MiuixIcon :icon="Delete" /></MiuixIconButton>
            <MiuixSwitch :model-value="a.enabled" :aria-label="`启用应用配置：${appNames(a.packages)}`" @click.stop @update:model-value="(v) => edit((c) => { c.apps[i].enabled = v; })" />
          </template>
        </Row>
      </MiuixCard>
      <p class="hint">{{ cfg.apps?.length ? '应用位于前台时生效，优先于场景规则。' : '暂无应用配置。例如：游戏位于前台时使用「性能」方案，并锁定最高刷新率。' }}</p>
      <MiuixButton class="wide" @click="openPage(AppRulePage)"><MiuixIcon :icon="Add" :size="20" />添加应用配置</MiuixButton>
    </Section>

    <Section title="刷新率锁定">
      <template #extra><Badge v-if="daemon?.refreshRate" tone="accent">正在锁定 {{ daemon.refreshRate }} Hz</Badge></template>
      <SwitchRow icon="speed" title="启用刷新率锁定" summary="应用位于前台时按应用配置锁定刷新率，防止系统将其降为 60 Hz" :model-value="refresh.enabled" @update:model-value="(v) => setRefresh({ enabled: v })" />
      <SwitchRow v-if="refresh.enabled" icon="shield" title="过热保护时暂停锁定" summary="过热保护触发期间由系统管理刷新率" :model-value="refresh.respectGuard" @update:model-value="(v) => setRefresh({ respectGuard: v })" />
    </Section>

    <Section title="游戏调度（Joyose）">
      <template #extra><Badge :tone="badge.tone">{{ badge.text }}</Badge></template>
      <SwitchRow
        icon="sports_esports"
        title="启用 Joyose 调教"
        summary="调整系统游戏加速服务的温控限帧与 CPU 上限，官方配置更新后自动重新应用"
        :disabled="!!st && !st.installed"
        :model-value="joy.enabled"
        @update:model-value="(v) => setJoy({ enabled: v })"
      />
      <template v-if="joy.enabled">
        <Row icon="device_thermostat" title="温控限帧" summary="游戏运行时按温度降低帧率，包括 PID 温度控制">
          <template #bottom><Segmented :model-value="joy.fpsMode" :options="[['stock', '官方'], ['relax', '放宽'], ['off', '关闭']]" @update:model-value="setFps" /></template>
        </Row>
        <SliderRow v-if="joy.fpsMode === 'relax'" title="限帧温度上调" :min="1" :max="10" :format="(v) => `+${v}°C`" :model-value="joy.fpsOffset" @update:model-value="(v) => setJoy({ fpsOffset: v })" />
        <Row icon="memory" title="游戏 CPU 上限" summary="游戏运行及降帧期间的 CPU 频率上限">
          <template #bottom><Segmented :model-value="joy.cpuMode" :options="[['stock', '官方'], ['raise', '提高'], ['max', '满频']]" @update:model-value="(v) => setJoy({ cpuMode: v })" /></template>
        </Row>
        <template v-if="joy.cpuMode === 'raise'">
          <Pick
            v-for="(c, i) in state.info.clusters"
            :key="c.policy"
            :title="`${clusterName(state.info.clusters, i)}上限不低于`"
            :summary="`CPU ${cpuRange(c.cpus)}`"
            :options="floorOptions(c, i)"
            :model-value="joy.cpuFloor[i] ?? 0"
            @update:model-value="(v) => setFloor(i, v)"
          />
        </template>
      </template>
      <template v-if="joy.enabled && cfg.guard.enabled" #hint>放宽后的限帧温度不超过过热保护触发温度 {{ cfg.guard.trip }}°C。</template>
    </Section>

    <Section v-if="joy.enabled && st?.installed" title="调教前后对比">
      <dl class="compare">
        <div v-for="r in rows" :key="r.name">
          <dt>{{ r.name }}</dt>
          <dd><span>官方</span>{{ r.before }}</dd>
          <dd :class="{ changed: r.changed }"><span>调教</span>{{ r.changed ? r.after : '不变' }}</dd>
        </div>
      </dl>
      <template #hint>官方版本 {{ st.officialVersion ?? '—' }}，已加载版本 {{ st.loadedVersion ?? '—' }}。官方配置更新后将自动重新生成。</template>
    </Section>
    <MiuixButton v-if="joy.enabled && st?.installed" class="wide" @click="joyoseApply"><MiuixIcon :icon="Refresh" :size="20" />立即重新应用</MiuixButton>
  </Page>
</template>

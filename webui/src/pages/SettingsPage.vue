<script setup>
import { computed } from 'vue';
import { MiuixArrowPreference } from 'miuix-vue';
import Glyph from '../components/Glyph.vue';
import Page from '../components/Page.vue';
import Pick from '../components/Pick.vue';
import Section from '../components/Section.vue';
import SwitchRow from '../components/SwitchRow.vue';
import { alert, openPage } from '../overlay.js';
import { ctl } from '../api.js';
import ImportPage from '../sheets/ImportPage.vue';
import TextPage from '../sheets/TextPage.vue';
import { edit, reapply, resetAll, restartDaemon, state } from '../store.js';

const cfg = computed(() => state.cfg);
const dev = computed(() => state.info.device);
const running = computed(() => state.status.daemon.running);
const INTERVALS = [1000, 2000, 3000, 5000].map((v) => [v, `${v / 1000} 秒`]);

const exportConfig = () => openPage(TextPage, { title: '导出配置', hint: '包含全部方案、规则与设置，可在「导入配置」中粘贴恢复。', text: JSON.stringify(cfg.value, null, 2) });
async function viewLoaded() {
  try {
    const r = await ctl('loaded');
    openPage(TextPage, { title: '当前加载的配置', hint: `${r.label}：${r.scene}，sconfig = ${r.sconfig}`, text: r.text });
  } catch (e) {
    alert('读取失败', e.message);
  }
}
const groups = computed(() => [
  ['运行', [
    ['restart_alt', running.value ? '重启守护进程' : '启动守护进程', running.value ? `运行中（PID ${state.status.daemon.state.pid}）` : '未运行', restartDaemon],
    ['play_arrow', '立即重新应用', '重新生成并写入当前方案', reapply],
  ]],
  ['配置', [
    ['upload', '导出配置', '将全部方案与规则导出为 JSON', exportConfig],
    ['download', '导入配置', '从 JSON 导入并覆盖当前配置', () => openPage(ImportPage)],
    ['code', '查看当前加载的配置', 'mi_thermald 正在使用的配置', viewLoaded],
    ['undo', '恢复官方温控', '停用温控调度并删除全部覆盖文件', resetAll],
  ]],
]);
</script>

<template>
  <Page title="设置">
    <Section v-for="([name, items], i) in groups" :key="name" :title="name">
      <template v-if="i === 0">
        <SwitchRow icon="lock" title="锁定覆盖文件" summary="防止覆盖文件被系统或云控配置替换（chattr +i）" :model-value="cfg.immutable" @update:model-value="(v) => edit((c) => { c.immutable = v; })" />
        <Pick icon="schedule" title="检测间隔" summary="规则与过热保护的检测频率，间隔越短响应越快" :options="INTERVALS" :model-value="cfg.interval" @update:model-value="(v) => edit((c) => { c.interval = v; })" />
      </template>
      <MiuixArrowPreference v-for="[icon, title, summary, run] in items" :key="icon" :title="title" :summary="summary" @click="run">
        <template #start><span class="row-icon"><Glyph :name="icon" :size="22" /></span></template>
      </MiuixArrowPreference>
    </Section>

    <Section title="关于">
      <dl class="kv list">
        <div><dt>模块版本</dt><dd>{{ state.info.version }}</dd></div>
        <div><dt>设备</dt><dd>{{ dev.model }}（{{ dev.codename }}）</dd></div>
        <div><dt>平台</dt><dd>{{ dev.soc }}</dd></div>
        <div><dt>系统</dt><dd>{{ dev.os }}（Android {{ dev.android }}）</dd></div>
        <div><dt>系统版本号</dt><dd>{{ dev.build }}</dd></div>
        <div><dt>温控传感器</dt><dd>{{ state.info.sensor }}</dd></div>
        <div><dt>场景配置</dt><dd>{{ state.scenes ? `${state.scenes.length} 个` : '—' }}</dd></div>
        <div><dt>配置密钥</dt><dd>{{ state.info.cipherKey === 0 ? '旧版' : '新版' }}</dd></div>
      </dl>
      <template #hint>通过 mi_thermald 的配置覆盖目录 /data/vendor/thermal/config 生效，不修改系统分区。停用或卸载模块后自动恢复官方温控。</template>
    </Section>
  </Page>
</template>

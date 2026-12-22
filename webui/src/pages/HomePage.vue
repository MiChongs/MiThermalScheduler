<script setup>
import { computed } from 'vue';
import { MiuixArrowPreference, MiuixCard } from 'miuix-vue';
import FreqBar from '../components/FreqBar.vue';
import Glyph from '../components/Glyph.vue';
import Page from '../components/Page.vue';
import Pick from '../components/Pick.vue';
import Section from '../components/Section.vue';
import TrendChart from '../components/TrendChart.vue';
import { baseProfile, clusterName, cpuRange, fmtT, isBoosted, mhz, tempTone } from '../labels.js';
import { appLabel, daemon, findProfile, profiles, setDefault, setPage, state } from '../store.js';

const s = computed(() => state.status);
const dev = computed(() => state.info.device);

const banner = computed(() => {
  const st = daemon.value;
  if (s.value.moduleDisabled) return { tone: '', icon: 'power_settings_new', title: '模块已停用', sub: '系统官方温控已恢复' };
  if (!s.value.daemon.running) return { tone: 'danger', icon: 'warning', title: '守护进程未运行', sub: '重启设备后自动启动，也可在设置中手动启动' };
  if (st.error) return { tone: 'danger', icon: 'warning', title: '应用失败', sub: `已回退官方温控：${st.error}` };
  if (st.guard) return { tone: 'danger', icon: 'shield', title: '过热保护已触发', sub: st.reason };
  if (!s.value.enabled || st.effective === 'stock') return { tone: '', icon: 'verified', title: '官方温控', sub: s.value.enabled ? st.reason : '温控调度未启用' };
  return { tone: 'ok', icon: findProfile(baseProfile(st))?.icon || 'tune', title: st.effectiveName, sub: `${st.reason}，接管 ${st.installed} 个场景` };
});

const features = computed(() => {
  const st = daemon.value;
  const c = state.cfg;
  return [
    { icon: 'shield', title: '过热保护', value: !c.guard.enabled ? '关闭' : st.guard ? '已触发' : `${c.guard.trip}°C`, tone: st.guard ? 'danger' : '', page: 'thermal' },
    { icon: 'battery_charging_full', title: '充电加速', value: !c.charge?.enabled ? '关闭' : isBoosted(st) ? '生效中' : '待充电', page: 'thermal' },
    { icon: 'speed', title: '刷新率锁定', value: st.refreshRate ? `${st.refreshRate} Hz` : c.refresh?.enabled === false ? '关闭' : '待机', page: 'apps' },
    { icon: 'sports_esports', title: '游戏调度（Joyose）', value: !c.joyose?.enabled ? '官方' : st.joyose ? '已调教' : '未生效', page: 'apps' },
  ];
});

const active = computed(() => (state.cfg.enabled ? state.cfg.active : 'stock'));
const options = computed(() => profiles.value.map((p) => [p.id, p.name]));
</script>

<template>
  <Page title="小米温控调度" :subtitle="`${dev.model} · ${dev.soc} · ${dev.os}`">
    <div class="hero">
      <MiuixCard class="hero-main" :class="banner.tone" press-feedback="sink" @click="setPage('thermal')">
        <Glyph class="hero-glyph" :name="banner.icon" :size="112" />
        <div class="hero-title">{{ banner.title }}</div>
        <div class="hero-sub">{{ banner.sub }}</div>
      </MiuixCard>
      <div class="hero-side">
        <MiuixCard>
          <div class="hero-label">温控传感器</div>
          <div class="hero-value" :class="tempTone(s.board)">{{ fmtT(s.board) }}<small>°C</small></div>
        </MiuixCard>
        <MiuixCard>
          <div class="hero-label">当前场景</div>
          <div class="hero-value text">{{ s.sceneLabel }}</div>
          <div class="hero-label">{{ daemon.foreground ? appLabel(daemon.foreground) : `sconfig ${s.sconfig}` }}</div>
        </MiuixCard>
      </div>
    </div>

    <Section>
      <Pick title="默认方案" :summary="findProfile(active)?.desc" :options="options" :model-value="active" @update:model-value="setDefault" />
    </Section>

    <Section>
      <MiuixArrowPreference v-for="f in features" :key="f.title" :title="f.title" @click="setPage(f.page)">
        <template #start><span class="row-icon"><Glyph :name="f.icon" :size="22" /></span></template>
        <template #end><span class="row-value" :class="f.tone">{{ f.value }}</span></template>
      </MiuixArrowPreference>
    </Section>

    <Section title="温度趋势">
      <TrendChart :points="state.hist" />
    </Section>

    <Section title="温度" plain>
      <div class="tiles">
        <MiuixCard v-for="t in s.temps" :key="t.id">
          <div class="tile-label">{{ t.label }}</div>
          <div class="tile-value" :class="tempTone(t.value, t.id)">{{ fmtT(t.value) }}<small>°C</small></div>
        </MiuixCard>
      </div>
    </Section>

    <Section title="性能上限">
      <FreqBar
        v-for="(c, i) in s.clusters"
        :key="c.policy"
        :name="clusterName(s.clusters, i)"
        :sub="`CPU ${cpuRange(c.cpus)}`"
        :cur="mhz(c.cur)"
        :max="mhz(c.max)"
        :hw="mhz(c.hw)"
      />
      <FreqBar v-if="s.gpu.hw" name="GPU" :sub="`等级 ${s.gpu.level}`" :cur="Math.round(s.gpu.cur / 1e6)" :max="Math.round(s.gpu.max / 1e6)" :hw="Math.round(s.gpu.hw / 1e6)" />
    </Section>

    <Section title="电池">
      <dl class="kv">
        <div><dt>电量</dt><dd>{{ s.battery.level }}%</dd></div>
        <div><dt>{{ s.battery.charging ? (isBoosted(daemon) ? '充电电流（加速）' : '充电电流') : '放电电流' }}</dt><dd>{{ Math.abs(s.battery.currentMa) }} mA</dd></div>
        <div><dt>电池温度</dt><dd>{{ fmtT(s.battery.temp) }}°C</dd></div>
        <div><dt>屏幕</dt><dd>{{ s.screenOn ? '亮屏' : '熄屏' }}</dd></div>
      </dl>
    </Section>
  </Page>
</template>

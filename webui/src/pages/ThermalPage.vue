<script setup>
import { computed } from 'vue';
import { MiuixButton, MiuixCard, MiuixIcon, MiuixIconButton, MiuixRadioButton, MiuixSwitch } from 'miuix-vue';
import { Add, Delete, ExpandLess, ExpandMore, More } from 'miuix-vue/icons';
import Badge from '../components/Badge.vue';
import Glyph from '../components/Glyph.vue';
import Page from '../components/Page.vue';
import Row from '../components/Row.vue';
import Section from '../components/Section.vue';
import SliderRow from '../components/SliderRow.vue';
import SwitchRow from '../components/SwitchRow.vue';
import { RISK, TRIGGERS, baseProfile, clone, isBoosted, profileSummary, ruleText, uid } from '../labels.js';
import { alert, ask, choose, openPage } from '../overlay.js';
import AutoRulePage from '../sheets/AutoRulePage.vue';
import EditorPage from '../sheets/EditorPage.vue';
import { daemon, deleteProfile, edit, findProfile, profileUsage, profiles, setDefault, setEnabled, state } from '../store.js';

const cfg = computed(() => state.cfg);
const sensor = computed(() => state.info.sensor || 'VIRTUAL-SENSOR0');

// ---------- 方案选择顺序 ----------
const steps = computed(() => {
  const st = daemon.value;
  const app = st?.reason?.startsWith('前台应用');
  return [
    ['过热保护', st?.guard],
    ['应用配置', app],
    ['场景规则', !!st?.ruleId && !app],
    ['默认方案', st?.reason?.startsWith('默认方案')],
  ];
});

// ---------- 方案 ----------
const isDefault = (p) => (cfg.value.enabled ? cfg.value.active === p.id : p.id === 'stock');
const isLive = (p) => cfg.value.enabled && baseProfile(daemon.value) === p.id;

function openNew() {
  openPage(EditorPage, {
    isNew: true,
    profile: { id: uid('p'), name: '新方案', desc: '', icon: 'tune', risk: 0, lock: '', categories: {}, game: {}, cpuFloor: {}, gpuMaxLevel: null, rules: {}, scenes: {} },
  });
}

async function menu(p) {
  const opts = [];
  opts.push({ value: 'detail', label: '查看处理方式', icon: 'help' });
  if (!p.builtin) opts.push({ value: 'edit', label: '编辑', icon: 'edit' });
  opts.push({ value: 'copy', label: p.builtin ? '基于此方案新建' : '复制', icon: 'content_copy' });
  if (!p.builtin) opts.push({ value: 'delete', label: '删除', icon: 'delete', danger: true });
  const v = await choose(p.name, opts);
  if (v === 'detail') alert(p.name, profileSummary(p, state.info.categories).join('\n'));
  if (v === 'edit') openPage(EditorPage, { profile: clone(p) });
  if (v === 'copy') openPage(EditorPage, { isNew: true, profile: { ...clone(p), id: uid('p'), name: `${p.name} 副本`, builtin: false } });
  if (v === 'delete') {
    const u = profileUsage(p.id);
    const notes = [];
    if (u.rules) notes.push(`使用此方案的 ${u.rules} 条场景规则将一并删除。`);
    if (u.apps) notes.push(`使用此方案的 ${u.apps} 条应用配置将不再切换方案；未设置刷新率的将一并删除。`);
    if (await ask({ title: `删除「${p.name}」？`, body: notes.join('\n') || '此操作无法撤销。', ok: '删除', danger: true })) deleteProfile(p.id);
  }
}

// ---------- 场景规则 ----------
const move = (i, d) => edit((c) => { c.rules.splice(i + d, 0, ...c.rules.splice(i, 1)); });
async function removeRule(i) {
  if (await ask({ title: '删除这条规则？', ok: '删除', danger: true })) edit((c) => { c.rules.splice(i, 1); }, '已删除');
}

// ---------- 过热保护 ----------
const setTrip = (v) => edit((c) => {
  c.guard.trip = v;
  if (c.guard.release >= v) c.guard.release = v - 3;
});

// ---------- 充电加速 ----------
const charge = computed(() => cfg.value.charge ?? { enabled: true, offset: 4, removeSic: false });
const setCharge = (patch) => edit((c) => { c.charge = { ...charge.value, ...patch }; });
const boosting = computed(() => state.status.battery.charging && isBoosted(daemon.value));
async function setSic(on) {
  if (on && !(await ask({
    title: '移除 SIC 电流控制？',
    body: '充电时将不再按温度闭环降低电流，电池温度会相应升高。电池自身的温度保护始终有效。',
    ok: '移除',
    danger: true,
  }))) return;
  setCharge({ removeSic: on });
}
</script>

<template>
  <Page title="温控">
    <Section>
      <SwitchRow
        icon="power_settings_new"
        title="启用温控调度"
        :summary="cfg.enabled ? '按以下顺序选择方案并接管系统温控' : '当前使用系统官方温控'"
        :model-value="cfg.enabled"
        @update:model-value="setEnabled"
      />
      <ol v-if="cfg.enabled" class="steps">
        <li v-for="[name, on] in steps" :key="name" :class="{ on }">{{ name }}</li>
      </ol>
      <template #hint>充电期间，在所选方案的基础上应用充电加速。</template>
    </Section>

    <Section title="默认方案" plain>
      <MiuixCard v-for="p in profiles" :key="p.id" class="profile" :class="{ on: isDefault(p) }">
        <Row :icon="p.icon || 'tune'" :title="p.name" :summary="p.desc || '无描述'" clickable @click="setDefault(p.id)">
          <template #tags>
            <Badge v-if="isLive(p)" tone="accent">生效中</Badge>
            <Badge v-if="RISK[p.risk]" :tone="RISK[p.risk].tone">{{ RISK[p.risk].label }}</Badge>
            <Badge v-if="!p.builtin">自定义</Badge>
          </template>
          <template #sub>
            <ul v-if="!p.builtin || (isDefault(p) && p.id !== 'stock')" class="profile-sum"><li v-for="t in profileSummary(p, state.info.categories)" :key="t">{{ t }}</li></ul>
          </template>
          <template #end>
            <MiuixRadioButton :model-value="isDefault(p)" :aria-label="`将「${p.name}」设为默认方案`" @click.stop @change="setDefault(p.id)" />
            <MiuixIconButton v-if="p.id !== 'stock'" :aria-label="`「${p.name}」的更多操作`" @click.stop="menu(p)"><MiuixIcon :icon="More" /></MiuixIconButton>
          </template>
        </Row>
      </MiuixCard>
      <MiuixButton class="wide" @click="openNew"><MiuixIcon :icon="Add" :size="20" />新建方案</MiuixButton>
    </Section>

    <Section title="场景规则" plain>
      <MiuixCard>
        <SwitchRow
          icon="automation"
          title="启用场景规则"
          summary="在充电、熄屏、低电量或高温时切换方案。前台应用已设置方案时，以应用配置为准"
          :model-value="cfg.automation"
          @update:model-value="(v) => edit((c) => { c.automation = v; })"
        />
      </MiuixCard>
      <MiuixCard v-for="(r, i) in cfg.rules" :key="r.id" :class="{ off: !r.enabled || !cfg.automation }">
        <Row
          :icon="TRIGGERS[r.kind]?.icon"
          :title="ruleText(r)"
          :summary="`切换到「${findProfile(r.profile)?.name ?? '已删除的方案'}」`"
          clickable
          @click="openPage(AutoRulePage, { rule: clone(r) })"
        >
          <template #tags><Badge v-if="daemon?.ruleId === r.id" tone="accent">生效中</Badge></template>
          <template #end>
            <MiuixSwitch :model-value="r.enabled" :aria-label="`启用规则：${ruleText(r)}`" @click.stop @update:model-value="(v) => edit((c) => { c.rules[i].enabled = v; })" />
          </template>
          <template #bottom>
            <div class="row-actions">
              <MiuixIconButton aria-label="上移" :disabled="i === 0" @click="move(i, -1)"><MiuixIcon :icon="ExpandLess" /></MiuixIconButton>
              <MiuixIconButton aria-label="下移" :disabled="i === cfg.rules.length - 1" @click="move(i, 1)"><MiuixIcon :icon="ExpandMore" /></MiuixIconButton>
              <span class="grow" />
              <MiuixIconButton aria-label="删除" @click="removeRule(i)"><MiuixIcon :icon="Delete" /></MiuixIconButton>
            </div>
          </template>
        </Row>
      </MiuixCard>
      <p class="hint">{{ cfg.rules.length ? '多条规则同时满足时，使用排在最前的一条。' : '暂无规则。例如：熄屏时切换到「清凉」。按应用切换方案请在「应用」页设置。' }}</p>
      <MiuixButton class="wide" @click="openPage(AutoRulePage)"><MiuixIcon :icon="Add" :size="20" />添加场景规则</MiuixButton>
    </Section>

    <Section title="过热保护">
      <template #extra><Badge v-if="daemon?.guard" tone="danger">已触发</Badge></template>
      <SwitchRow
        icon="shield"
        title="启用过热保护"
        :summary="daemon?.guard ? '已触发，当前临时使用官方温控' : '温度过高时临时恢复官方温控，回落后自动解除'"
        :model-value="cfg.guard.enabled"
        @update:model-value="(v) => edit((c) => { c.guard.enabled = v; })"
      />
      <template v-if="cfg.guard.enabled">
        <SliderRow title="触发温度" :min="44" :max="58" :format="(v) => `${v}°C`" :model-value="cfg.guard.trip" @update:model-value="setTrip" />
        <SliderRow title="恢复温度" :min="35" :max="cfg.guard.trip - 1" :format="(v) => `${v}°C`" :model-value="cfg.guard.release" @update:model-value="(v) => edit((c) => { c.guard.release = v; })" />
      </template>
      <template #hint>
        <template v-if="cfg.guard.enabled">以温控传感器 {{ sensor }} 的读数为准，该数值接近机身温度。触发温度同时是各方案与 Joyose 限帧的放宽上限。</template>
        <template v-else><Glyph name="warning" :size="14" /> 关闭后，高温时不会自动恢复官方温控。使用「性能」「极限」方案时建议开启。</template>
      </template>
    </Section>

    <Section title="充电加速">
      <template #extra><Badge v-if="boosting" tone="accent">生效中</Badge></template>
      <SwitchRow
        icon="battery_charging_full"
        title="启用充电加速"
        summary="充电期间放宽充电限流，断开充电器后自动恢复"
        :model-value="charge.enabled"
        @update:model-value="(v) => setCharge({ enabled: v })"
      />
      <template v-if="charge.enabled">
        <SliderRow title="限流门限上调" :min="1" :max="8" :format="(v) => `+${v}°C`" :model-value="charge.offset" @update:model-value="(v) => setCharge({ offset: v })" />
        <SwitchRow
          title="移除 SIC 电流控制"
          :summary="state.info.hasSic ? '移除按温度闭环调节充电电流的规则，充电更快，发热相应增加' : '本机官方配置中没有 SIC 规则，无需设置'"
          :disabled="!state.info.hasSic"
          :model-value="state.info.hasSic && charge.removeSic"
          @update:model-value="setSic"
        />
      </template>
      <template v-if="charge.enabled && state.info.chargeStart" #hint>
        本机官方规则自 {{ state.info.chargeStart }}°C 起限制充电电流，上调后为 {{ state.info.chargeStart + charge.offset }}°C。
      </template>
    </Section>
  </Page>
</template>

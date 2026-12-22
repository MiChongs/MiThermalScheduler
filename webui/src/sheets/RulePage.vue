<script setup>
// 单条规则微调
import { inject, reactive } from 'vue';
import { MiuixButton, MiuixIcon, MiuixIconButton, MiuixInput } from 'miuix-vue';
import { Add, Delete } from 'miuix-vue/icons';
import Section from '../components/Section.vue';
import SheetPage from '../components/SheetPage.vue';
import SwitchRow from '../components/SwitchRow.vue';
import { alert } from '../overlay.js';
import { field, fromC, isTempRule, toC } from '../rules.js';

const props = defineProps({ draft: { type: Object, required: true }, file: { type: String, required: true }, sec: { type: Object, required: true } });
const page = inject('page');
const key = `${props.file}#${props.sec.base}`;
const legacy = `${props.file}#${props.sec.name}`;
const base = props.draft.rules[key] ?? props.draft.rules[legacy] ?? {};
const get = (k) => field(props.sec, k);
const temp = isTempRule(props.sec);
const show = (v = '') => (temp ? toC(v) : v);
const parse = (v) => (temp ? fromC(v.trim()) : v.trim());

const trig = base.trig ?? get('trig');
const clr = base.clr ?? get('clr');
const target = base.target ?? get('target');
const s = reactive({
  disabled: !!base.disabled,
  polling: base.polling ?? get('polling')[0] ?? '',
  rows: Array.from({ length: Math.max(trig.length, clr.length, target.length) }, (_, i) => ({ trig: show(trig[i]), clr: show(clr[i]), target: target[i] ?? '' })),
});

function clear() {
  delete props.draft.rules[key];
  // v2.4 及以前以完整段名保存
  if (legacy !== key) delete props.draft.rules[legacy];
}

async function save() {
  if (s.disabled) {
    clear();
    props.draft.rules[key] = { disabled: true };
    return true;
  }
  const rows = s.rows.filter((r) => r.trig !== '' || r.clr !== '' || r.target !== '');
  // 不含 clr 的规则（如 monitor 类）允许该列整体留空
  const cols = { trig: rows.map((r) => parse(r.trig)), clr: rows.map((r) => parse(r.clr)), target: rows.map((r) => r.target.trim()) };
  for (const [k, name] of [['trig', '触发'], ['clr', '解除'], ['target', '目标']]) {
    const filled = cols[k].filter((v) => v !== '').length;
    if (filled !== 0 && filled !== rows.length) {
      await alert('档位不完整', `请填写每一档的「${name}」值，或删除多余的档位。`, '好');
      return false;
    }
    if (!filled) cols[k] = [];
  }
  if (!cols.trig.length && get('trig').length) {
    await alert('缺少档位', '规则至少需要一档触发条件。如需去掉此规则，请关闭「启用此规则」。', '好');
    return false;
  }
  if (s.polling !== '' && !/^\d+$/.test(s.polling)) {
    await alert('轮询间隔无效', '请填写整数毫秒数。', '好');
    return false;
  }
  const o = { disabled: false };
  for (const k of ['trig', 'clr', 'target']) if (cols[k].join(' ') !== get(k).join(' ')) o[k] = cols[k];
  if (s.polling !== (get('polling')[0] ?? '')) o.polling = s.polling;
  clear();
  if (Object.keys(o).length > 1) props.draft.rules[key] = o;
  return true;
}

function reset() {
  clear();
  page.close();
}
const addRow = () => s.rows.push({ ...(s.rows.at(-1) ?? { trig: '', clr: '', target: '' }) });
</script>

<template>
  <SheetPage :title="sec.name" :value="() => s" :save="save">
    <Section>
      <dl class="kv list">
        <div><dt>算法</dt><dd>{{ get('algo_type').join(' ') || '—' }}</dd></div>
        <div><dt>传感器</dt><dd>{{ get('sensor').join(' ') || '—' }}</dd></div>
        <div><dt>设备</dt><dd>{{ get('device').join(' ') || '—' }}</dd></div>
      </dl>
    </Section>
    <Section>
      <SwitchRow title="启用此规则" :summary="`关闭后从${file === '*' ? '所有场景' : '该场景'}中移除此规则`" :model-value="!s.disabled" @update:model-value="s.disabled = !$event" />
    </Section>
    <template v-if="!s.disabled">
      <Section title="轮询间隔" plain><MiuixInput v-model="s.polling" label="毫秒" inputmode="numeric" /></Section>
      <Section title="档位" :hint="`${temp ? '触发与解除的单位为 °C。' : ''}目标值的含义取决于设备：CPU 为频率（kHz），GPU 与 NPU 为限制等级，充电为电流等级；多个设备的目标值以「+」连接。`">
        <div class="levels">
          <div class="levels-head"><span>#</span><span>触发</span><span>解除</span><span>目标</span><span /></div>
          <div v-for="(r, i) in s.rows" :key="i" class="levels-row">
            <span>{{ i + 1 }}</span>
            <input v-model="r.trig" inputmode="decimal" :aria-label="`第 ${i + 1} 档触发值`">
            <input v-model="r.clr" inputmode="decimal" :aria-label="`第 ${i + 1} 档解除值`">
            <input v-model="r.target" :aria-label="`第 ${i + 1} 档目标值`">
            <MiuixIconButton :aria-label="`删除第 ${i + 1} 档`" @click="s.rows.splice(i, 1)"><MiuixIcon :icon="Delete" :size="20" /></MiuixIconButton>
          </div>
        </div>
      </Section>
      <MiuixButton class="wide" @click="addRow"><MiuixIcon :icon="Add" :size="20" />添加档位</MiuixButton>
    </template>
    <MiuixButton class="wide" @click="reset">恢复默认</MiuixButton>
  </SheetPage>
</template>

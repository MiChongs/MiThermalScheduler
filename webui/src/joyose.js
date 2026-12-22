// Joyose 官方配置与调教配置的对比展示

/** "10:0,45:110,46:90" → "45°C 时 110 帧，46°C 时 90 帧" */
function fpsTable(s) {
  if (!s) return '';
  const items = s
    .split(',')
    .map((it) => it.split(':').map(Number))
    .filter(([t]) => t >= 30)
    .map(([t, v]) => `${t}°C ${v === 0 ? '不限帧' : `${v} 帧`}`);
  return items.length ? items.join('，') : '不限帧';
}

/** "com.tencent.tmgp.sgame@120#10:0,45:110" → 120 档的表 */
function cgame(list) {
  const s = (list ?? []).find((x) => x.startsWith('com.tencent.tmgp.sgame@'));
  const seg = s?.split('@')[1].split(';').find((x) => x.startsWith('120#'));
  return seg ? fpsTable(seg.split('#')[1]) : '';
}

/** "120#10:0 0 0 0 0 0,44:45 122 60 20 2 3" → "44°C 起控制在 45°C（60–122 帧）" */
function pid(s) {
  const item = s?.split('#')[1]?.split(',').find((x) => Number(x.split(':')[0]) >= 30);
  if (!item) return '';
  const [t, params] = item.split(':');
  const [target, max, min] = params.split(' ');
  return `${t}°C 起控制在 ${target}°C（${min}–${max} 帧）`;
}

const caps = (arr) => (arr?.length ? `${arr.map((v) => (v / 1e6).toFixed(2)).join(' / ')} GHz` : '');

/** 官方配置中不存在的项目不显示 */
export function compareJoyose(st) {
  const o = st.official ?? {};
  const t = st.tuned ?? {};
  return [
    ['王者荣耀温控限帧', cgame(o.cgameDf), cgame(t.cgameDf), '已移除'],
    ['王者荣耀 PID 温度控制', pid(o.sgamePid120), pid(t.sgamePid120), '已移除'],
    ['全局限帧（性能优化开启）', fpsTable(o.dynamicFps), fpsTable(t.dynamicFps), '不限帧'],
    ['全局限帧（性能优化关闭）', fpsTable(o.dynamicFpsM), fpsTable(t.dynamicFpsM), '不限帧'],
    ['通用游戏 CPU 上限', caps(o.foregroundMa), caps(t.foregroundMa), '不限制'],
    ['王者荣耀 CPU 上限', caps(o.sgameMa), caps(t.sgameMa), '不限制'],
    ['王者荣耀限帧 110 时的 CPU 上限', caps(o.sgameDfMa?.['110']), caps(t.sgameDfMa?.['110']), '不限制'],
  ]
    .filter(([, before, after]) => before || after)
    .map(([name, before, after, none]) => ({ name, before: before || '未设置', after: after || none, changed: before !== after }));
}

// 官方规则段的读取与换算

export const field = (sec, k) => sec.kv.find(([key]) => key === k)?.[1] ?? [];

const isNum = (v) => /^-?\d+(\.\d+)?$/.test(v);

/** 触发值是否为温度（毫度）；电量、等级等规则的数值较小，按原样显示 */
export const isTempRule = (sec) => {
  const trig = field(sec, 'trig');
  return trig.length > 0 && trig.every((v) => isNum(v) && Math.abs(Number(v)) >= 1000);
};

/** 毫度 → °C */
export const toC = (v) => (isNum(v) ? String(Number(v) / 1000) : v);

/** °C → 毫度 */
export const fromC = (v) => (isNum(v) ? String(Math.round(Number(v) * 1000)) : v);

export function ruleSummary(sec) {
  const trig = field(sec, 'trig');
  let range = trig.join(' ');
  if (isTempRule(sec)) {
    const t = trig.map((v) => Number(v) / 1000);
    const lo = Math.min(...t);
    const hi = Math.max(...t);
    range = lo === hi ? `${lo}°C` : `${lo}–${hi}°C`;
  }
  return [field(sec, 'device').join(' '), trig.length ? `${trig.length} 档` : '', range].filter(Boolean).join('，');
}

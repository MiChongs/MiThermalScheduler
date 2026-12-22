// 文案、分类与格式化

export const CAT_ICONS = {
  cpu: 'memory',
  core: 'developer_board',
  gpu: 'deployed_code',
  npu: 'neurology',
  charge: 'battery_charging_full',
  wireless: 'contactless',
  boost: 'rocket_launch',
  display: 'light_mode',
  net: 'cell_tower',
  warn: 'warning',
  other: 'more_horiz',
  sensor: 'sensors',
  bcl: 'battery_alert',
  system: 'settings',
};

/** 始终保留、不参与方案处理的规则分类 */
export const PROTECTED = ['sensor', 'bcl', 'system'];

export const TRIGGERS = {
  charging: { name: '充电时', icon: 'battery_charging_full', desc: '连接充电器时' },
  screenOff: { name: '熄屏时', icon: 'mobile_off', desc: '屏幕关闭时' },
  batteryBelow: { name: '低电量', icon: 'battery_alert', desc: '电量低于设定值时' },
  tempAbove: { name: '高温时', icon: 'device_thermostat', desc: '温控传感器达到设定温度时' },
};

export const PROFILE_ICONS = ['tune', 'verified', 'ac_unit', 'eco', 'balance', 'speed', 'sports_esports', 'bolt', 'local_fire_department', 'rocket_launch', 'nightlight', 'star', 'favorite', 'science'];

export const RISK = [null, { label: '注意', tone: 'warn' }, { label: '高风险', tone: 'danger' }];

export const mhz = (khz) => Math.round(khz / 1000);
export const fmtT = (t) => (Number.isFinite(t) ? t.toFixed(1) : '--');
export const signed = (n) => `${n > 0 ? '+' : ''}${n}`;

/** "4 5 6 7" → "4–7" */
export function cpuRange(cpus) {
  const l = cpus.trim().split(/\s+/);
  return l.length > 1 ? `${l[0]}–${l.at(-1)}` : l[0];
}

/**
 * CPU 簇名称。各平台的簇数量与起始核心不同，按位置命名：
 * 两簇且低频簇达到 3 GHz 以上为全大核设计（如 SM8750 / SM8850），否则为小核 + 大核；
 * 三簇及以上首簇为小核、末簇为超大核。
 */
export function clusterName(clusters, i) {
  const n = clusters.length;
  if (n <= 1) return 'CPU';
  if (n === 2) {
    const allBig = clusters[0].hw >= 3_000_000;
    return i === 0 ? (allBig ? '性能核' : '小核') : allBig ? '超级核' : '大核';
  }
  if (i === 0) return '小核';
  return i === n - 1 ? '超大核' : '大核';
}

/** 芯片结温远高于机身与电池温度，使用单独的门限 */
export function tempTone(t, id = '') {
  const [warn, danger] = ['cpu', 'gpu'].includes(id) ? [80, 95] : [42, 48];
  if (t >= danger) return 'danger';
  return t >= warn ? 'warn' : '';
}

export const isBoosted = (state) => !!state?.effective?.endsWith('+charge');
export const baseProfile = (state) => (state?.effective ?? '').replace(/\+charge$/, '');

/** 温控日志中的设备 → 规则分类 */
export function deviceCategory(d) {
  if (/^hotplug/.test(d)) return 'core';
  if (/^(cpu|lmh)/.test(d)) return 'cpu';
  if (/^gpu/.test(d)) return 'gpu';
  if (/^cdsp/.test(d)) return 'npu';
  if (/^(wireless|wls)/.test(d)) return 'wireless';
  if (/^(battery|thermal_fcc)/.test(d)) return 'charge';
  if (/bright|backlight/.test(d)) return 'display';
  if (/^(modem|wifi|market|ntn|poor)/.test(d)) return 'net';
  if (/^temp_state/.test(d)) return 'warn';
  if (/^(VIRTUAL|BAT)/.test(d)) return 'sensor';
  return 'other';
}

export function ruleText(r) {
  if (r.kind === 'batteryBelow') return `电量低于 ${r.value}%`;
  if (r.kind === 'tempAbove') return `温控传感器 ≥ ${r.value}°C`;
  return TRIGGERS[r.kind]?.desc ?? '';
}

/** 方案内容摘要 */
export function profileSummary(p, categories) {
  if (p.id === 'stock') return ['不做任何修改'];
  const names = Object.fromEntries(categories.map((c) => [c.id, c.name]));
  const out = [];
  const describe = (map, prefix) => {
    const groups = {};
    for (const [id, r] of Object.entries(map ?? {})) {
      let label = null;
      if (r.mode === 'offset') label = [r.start ? `${r.start}°C 起控` : '', r.offset ? `${signed(r.offset)}°C` : ''].filter(Boolean).join('，') || null;
      if (r.mode === 'first') label = '仅留首档';
      if (r.mode === 'defer') label = r.value <= 20 ? '始终限制' : `${r.value}°C 起限制`;
      if (r.mode === 'curve') label = '内置曲线';
      if (r.mode === 'disable') label = '移除';
      if (r.mode === 'keep' && prefix) label = '保持官方';
      if (label) (groups[label] ??= []).push(names[id] ?? id);
    }
    for (const [label, list] of Object.entries(groups)) out.push(`${prefix}${label}：${list.join('、')}`);
  };
  describe(p.categories, '');
  describe(p.game, '游戏场景 ');
  const floors = Object.values(p.cpuFloor ?? {}).filter(Boolean).length;
  if (floors) out.push(`CPU 降频下限：${floors} 个簇`);
  if (p.gpuMaxLevel != null) out.push(`GPU 降频等级不超过 ${p.gpuMaxLevel}`);
  if (p.lock) out.push(`锁定场景：${p.lock}`);
  const rules = Object.keys(p.rules ?? {}).length;
  if (rules) out.push(`规则微调：${rules} 条`);
  const scenes = Object.values(p.scenes ?? {}).filter((s) => s.mode !== 'profile').length;
  if (scenes) out.push(`单独设置的场景：${scenes} 个`);
  return out.length ? out : ['与官方一致'];
}

export const clone = (o) => JSON.parse(JSON.stringify(o));
export const uid = (prefix) => `${prefix}${Date.now().toString(36)}${Math.random().toString(36).slice(2, 6)}`;

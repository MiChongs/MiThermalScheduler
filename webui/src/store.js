// 全局状态与操作
import { computed, reactive } from 'vue';
import { MOD, ctl, exec, hasKsu, listApps, saveConfig } from './api.js';
import { clone } from './labels.js';
import { alert, ask, busy, toast } from './overlay.js';

const HISTORY = 90;
const POLL = 2000;

export const PAGES = ['home', 'thermal', 'apps', 'logs', 'settings'];

export const state = reactive({
  fatal: '',
  page: 0,
  info: null,
  cfg: null,
  status: null,
  scenes: null,
  logs: null,
  joyose: null,
  apps: null,
  hist: [],
});

export const daemon = computed(() => state.status?.daemon.state ?? null);
export const profiles = computed(() => [...(state.info?.builtins ?? []), ...(state.cfg?.profiles ?? []).map((p) => ({ ...p, builtin: false }))]);
export const findProfile = (id) => profiles.value.find((p) => p.id === id);
const labels = computed(() => new Map((state.apps ?? []).map((a) => [a.pkg, a.label])));
export const appLabel = (pkg) => labels.value.get(pkg) ?? pkg;

let savedCfg = null;
let timer = 0;

export async function init() {
  if (!hasKsu()) {
    state.fatal = '请在 KernelSU 管理器中打开此 WebUI。';
    return;
  }
  busy.value = '正在连接后端…';
  try {
    await loadInfo();
    await poll();
    loadScenes().catch((e) => toast(`读取场景配置失败：${e.message}`));
    loadJoyose();
    listApps().then((apps) => { state.apps = apps; }, () => { state.apps = []; });
  } catch (e) {
    state.fatal = `无法连接后端：${e.message}`;
  }
  busy.value = '';
  document.addEventListener('visibilitychange', () => (document.hidden ? clearTimeout(timer) : poll()));
}

// ---------- 数据 ----------
async function loadInfo() {
  state.info = await ctl('info');
  state.cfg = clone(state.info.config);
  savedCfg = clone(state.cfg);
}

let polling = null;
export function poll() {
  // 正在读取时共用同一次请求，避免并发轮询
  return (polling ??= doPoll().finally(() => { polling = null; }));
}

async function doPoll() {
  clearTimeout(timer);
  try {
    const s = await ctl('status');
    state.status = s;
    const cpu = s.temps.find((t) => t.id === 'cpu')?.value;
    state.hist = [...state.hist, { t: Date.now(), board: s.board, cpu: Number.isFinite(cpu) ? cpu : null }].slice(-HISTORY);
    if (PAGES[state.page] === 'logs') await loadLogs();
  } catch {
    // 偶发失败时保持上一份状态
  }
  clearTimeout(timer);
  if (!document.hidden && state.info) timer = setTimeout(poll, POLL);
}

export async function loadScenes() {
  if (state.scenes) return;
  const data = await ctl('scenes');
  const normal = state.info.normalScene;
  state.scenes = data.scenes.sort((a, b) => Number(b.file === normal) - Number(a.file === normal) || a.label.localeCompare(b.label, 'zh'));
}

export async function loadLogs() {
  state.logs = await ctl('log -n 200');
}

export async function loadJoyose(delay = 0) {
  if (delay) await new Promise((r) => setTimeout(r, delay));
  try {
    state.joyose = await ctl('joyose status');
  } catch (e) {
    state.joyose = { installed: false, error: e.message };
  }
}

export function setPage(id) {
  state.page = typeof id === 'number' ? id : PAGES.indexOf(id);
  if (PAGES[state.page] === 'logs') loadLogs().catch(() => {});
  if (PAGES[state.page] === 'apps') loadJoyose();
}

// ---------- 配置保存 ----------
let saving = null;
let dirty = false;
let pendingMsg = '';

/**
 * 修改配置并保存。界面立即更新；保存串行进行，连续修改只保存最后的配置。
 * 校验失败时回滚到最近一次保存成功的配置。返回是否保存成功。
 */
export function edit(mutate, msg = '') {
  mutate(state.cfg);
  dirty = true;
  if (msg) pendingMsg = msg;
  return (saving ??= flush());
}

async function flush() {
  let ok = true;
  while (dirty) {
    dirty = false;
    const snapshot = clone(state.cfg);
    try {
      const r = await saveConfig(snapshot);
      savedCfg = snapshot;
      if (r.warning) toast(`配置已保存，应用失败：${r.warning}`);
      else if (!dirty && pendingMsg) toast(pendingMsg);
    } catch (e) {
      ok = false;
      dirty = false;
      state.cfg = clone(savedCfg);
      await alert('保存失败', e.message);
    }
  }
  pendingMsg = '';
  saving = null;
  setTimeout(poll, 1500);
  return ok;
}

/** 以导入的配置覆盖当前配置。旧版本配置由后端迁移，保存后重新读取 */
export async function importConfig(next) {
  const ok = await edit(() => { state.cfg = { version: 2, ...next }; }, '配置已导入');
  if (ok) await loadInfo();
  return ok;
}

// ---------- 方案 ----------
export async function setDefault(id) {
  const p = findProfile(id);
  if (!p) return;
  const g = state.cfg.guard;
  if (p.risk >= 2 && !(await ask({
    title: `启用「${p.name}」？`,
    body: `${p.desc}\n\n此方案会显著放宽温控限制，${g.enabled ? `过热保护将在 ${g.trip}°C 时介入。` : '且过热保护当前已关闭，请谨慎使用。'}`,
    ok: '启用',
    danger: true,
  }))) return;
  await edit((c) => {
    if (id === 'stock') c.enabled = false;
    else {
      c.enabled = true;
      c.active = id;
    }
  }, id === 'stock' ? '已恢复官方温控' : `默认方案：${p.name}`);
}

export function setEnabled(on) {
  return edit((c) => {
    c.enabled = on;
    if (on && c.active === 'stock') c.active = 'balanced';
  }, on ? '温控调度已启用' : '已恢复官方温控');
}

/** 引用某方案的场景规则与应用配置数量 */
export function profileUsage(id) {
  return {
    rules: state.cfg.rules.filter((r) => r.profile === id).length,
    apps: (state.cfg.apps ?? []).filter((a) => a.profile === id).length,
  };
}

export function deleteProfile(id) {
  return edit((c) => {
    c.profiles = c.profiles.filter((x) => x.id !== id);
    c.rules = c.rules.filter((r) => r.profile !== id);
    // 应用配置还可能包含刷新率锁定，只清除方案；两者皆无时才移除
    c.apps = (c.apps ?? []).map((a) => (a.profile === id ? { ...a, profile: '' } : a)).filter((a) => a.profile || a.refresh);
    if (c.active === id) c.active = 'balanced';
  }, '已删除');
}

/** 按 id 新增或替换列表项 */
export function upsert(list, item) {
  const i = list.findIndex((x) => x.id === item.id);
  if (i >= 0) list[i] = item;
  else list.push(item);
}

// ---------- 维护 ----------
export async function restartDaemon() {
  busy.value = '正在重启守护进程…';
  await exec(
    `P=$(cat /data/adb/mi_thermal_m3/daemon.pid 2>/dev/null); `
    + `if [ -n "$P" ] && grep -q thermalctl "/proc/$P/cmdline" 2>/dev/null; then kill "$P"; `
    + `for i in 1 2 3 4 5 6 7 8; do [ -d "/proc/$P" ] || break; sleep 1; done; fi; `
    + `setsid nohup sh ${MOD}/run-daemon.sh >/dev/null 2>&1 < /dev/null &`,
  );
  await new Promise((r) => setTimeout(r, 2500));
  await poll();
  busy.value = '';
  toast(state.status?.daemon.running ? '守护进程已启动' : '守护进程启动失败，请查看模块日志');
}

async function withBusy(text, failTitle, fn) {
  busy.value = text;
  try {
    toast(await fn());
  } catch (e) {
    busy.value = '';
    await alert(failTitle, e.message);
  }
  busy.value = '';
  poll();
}

export const reapply = () => withBusy('正在应用…', '应用失败', async () => {
  await ctl('apply');
  return '已重新应用';
});

export async function resetAll() {
  if (!(await ask({ title: '恢复官方温控？', body: '将停用温控调度并删除全部覆盖文件，已有方案与规则将保留。', ok: '恢复', danger: true }))) return;
  await withBusy('正在恢复…', '恢复失败', async () => {
    await ctl('reset');
    await loadInfo();
    return '已恢复官方温控';
  });
}

export const joyoseApply = () => withBusy('正在应用 Joyose 调教…', '应用失败', async () => {
  const r = await ctl('joyose apply');
  state.joyose = r.status;
  return r.result ?? '配置未变化，无需重新应用';
});


// 二级页面栈、对话框、提示与忙碌状态。页面栈与对话框接入浏览历史，系统返回手势逐层关闭
import { markRaw, ref, shallowReactive, shallowRef, watch } from 'vue';
import { dismissNewestSnackbar, showSnackbar } from 'miuix-vue';

export const stack = shallowReactive([]);
export const dialog = shallowRef(null);
export const busy = ref('');

let seq = 0;

/** 打开二级页面；页面内通过 usePage() 取得关闭方法 */
export function openPage(comp, props = {}) {
  stack.push({ id: ++seq, comp: markRaw(comp), props, guard: null });
}

/** 直接关闭指定页面（以及叠加在其上的页面） */
export function closePage(entry) {
  const i = stack.indexOf(entry);
  if (i >= 0) stack.splice(i);
}

/** 请求关闭：页面设置了 guard 时需其返回 true */
export async function requestClose(entry) {
  if (!entry.guard || (await entry.guard())) closePage(entry);
}

function openDialog(d) {
  dialog.value?.resolve(dialog.value.dismiss);
  return new Promise((resolve) => {
    dialog.value = { id: ++seq, ...d, resolve };
  });
}

export function finishDialog(value) {
  const d = dialog.value;
  dialog.value = null;
  d?.resolve(value);
}

export const ask = ({ title, body = '', ok = '确定', cancel = '取消', danger = false }) =>
  openDialog({ title, body, ok, cancel, danger, dismiss: false });

export const alert = (title, body = '', ok = '知道了') => ask({ title, body, ok, cancel: null });

/** 选项列表对话框；取消时返回 null */
export const choose = (title, options) => openDialog({ title, body: '', options, cancel: '取消', dismiss: null });

/** 连续操作时只保留最新一条提示 */
export function toast(message) {
  dismissNewestSnackbar();
  showSnackbar({ message, duration: 2800 });
}

// ---------- 与浏览历史同步 ----------
let depth = 0;
let rewinding = false;
let timer = 0;
const wanted = () => stack.length + (dialog.value ? 1 : 0);

function sync() {
  clearTimeout(timer);
  // 延后一拍，合并「关闭对话框后立即打开页面」等连续变化
  timer = setTimeout(() => {
    if (rewinding) return;
    const n = wanted();
    while (depth < n) history.pushState({ depth: ++depth }, '');
    if (depth > n) {
      rewinding = true;
      history.go(n - depth);
      depth = n;
    }
  });
}

export function initHistory() {
  depth = history.state?.depth ?? 0;
  window.addEventListener('popstate', (e) => {
    if (rewinding) {
      rewinding = false;
    } else {
      depth = e.state?.depth ?? 0;
      if (dialog.value) finishDialog(dialog.value.dismiss);
      else if (stack.length) requestClose(stack.at(-1));
    }
    sync();
  });
  watch(wanted, sync);
  sync();
}

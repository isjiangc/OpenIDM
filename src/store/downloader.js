import { reactive, computed } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { locale, t, setLocale, applyLocale, initLocale } from '../i18n';

export { locale, t, setLocale, applyLocale, initLocale };

const THEME_KEY = 'openidm-theme';
const savedTheme = localStorage.getItem(THEME_KEY);
const initialTheme = ['light', 'dark', 'system'].includes(savedTheme) ? savedTheme : 'light';

export const store = reactive({
  tasks: [], selected: null, category: 'all', search: '', notice: '',
  downloadDir: '', refreshing: false, showNewDownload: false, showAbout: false,
  contextMenu: { show: false, x: 0, y: 0, id: null }, langMenu: false,
  deleteConfirm: { show: false, id: null, name: '' }, deleteFile: false,
  theme: initialTheme, dark: false,
});

const systemDark = window.matchMedia ? window.matchMedia('(prefers-color-scheme: dark)') : null;
export function applyTheme(mode = store.theme) {
  const dark = mode === 'dark' || (mode === 'system' && !!systemDark?.matches);
  document.documentElement.dataset.theme = dark ? 'dark' : 'light';
  store.dark = dark;
}
export function setTheme(mode) {
  store.theme = mode;
  localStorage.setItem(THEME_KEY, mode);
  applyTheme(mode);
}
export function toggleTheme() { setTheme(store.dark ? 'light' : 'dark'); }
systemDark?.addEventListener?.('change', () => { if (store.theme === 'system') applyTheme(); });

export async function call(cmd, args = {}) {
  try { return await invoke(cmd, args); }
  catch (err) { setNotice(t('notice.error', { msg: err })); console.error(cmd, err); throw err; }
}
export function setNotice(text) { store.notice = text; }
export function normalizeStatus(task) { return String(task.status || '').toUpperCase(); }

export async function refresh() {
  if (store.refreshing) return;
  store.refreshing = true;
  try {
    const list = await call('list_tasks');
    store.tasks = list.map((v) => ({ ...v, status: normalizeStatus(v) }));
    if (!store.tasks.some((v) => v.id === store.selected)) store.selected = null;
  } catch (_) {} finally { store.refreshing = false; }
}

export const counts = computed(() => {
  const list = store.tasks;
  return {
    all: list.length,
    active: list.filter((x) => ['DOWNLOADING','PAUSED','QUEUED','FAILED'].includes(x.status)).length,
    completed: list.filter((x) => x.status === 'COMPLETED').length,
    failed: list.filter((x) => x.status === 'FAILED').length,
  };
});
export const totalSpeed = computed(() => store.tasks.filter((v) => v.status === 'DOWNLOADING').reduce((s,v) => s + (Number(v.speed)||0), 0));
export const selectedTask = computed(() => store.tasks.find((v) => v.id === store.selected) || null);

export function downloaded(task) { return (task.segments || []).reduce((s, seg) => s + (seg.done || 0), 0); }
export function progress(task) { return task.total ? Math.min(1, Math.max(0, downloaded(task) / task.total)) : 0; }

export function formatBytes(bytes) {
  const units = ['B','KB','MB','GB','TB'];
  let value = Number(bytes || 0), unit = 0;
  while (value >= 1024 && unit < units.length - 1) { value /= 1024; unit++; }
  return unit === 0 ? `${Math.round(value)} ${units[unit]}` : `${value.toFixed(1)} ${units[unit]}`;
}
export function formatSpeed(bps) { return (!bps || bps <= 0) ? '0 KB/s' : `${formatBytes(bps)}/s`; }
export function formatEta(task) {
  if (task.status !== 'DOWNLOADING' || !task.speed || !task.total) return '--';
  const secs = Math.round(Math.max(0, task.total - downloaded(task)) / task.speed);
  if (secs >= 3600) return `${Math.floor(secs/3600)}${t('time.h')}${Math.floor((secs%3600)/60)}${t('time.m')}`;
  if (secs >= 60) return `${Math.floor(secs/60)}${t('time.m')}${secs%60}${t('time.s')}`;
  return `${secs}${t('time.s')}`;
}
export function statusLabel(code) {
  const key = `status.${code}`;
  const label = t(key);
  return label === key ? code : label;
}

export const visibleTasks = computed(() => {
  const q = store.search.trim().toLowerCase();
  return store.tasks.filter((task) => {
    switch (store.category) {
      case 'active': return ['DOWNLOADING','PAUSED','QUEUED','FAILED'].includes(task.status);
      case 'completed': return task.status === 'COMPLETED';
      case 'failed': return task.status === 'FAILED';
      default: return true;
    }
  }).filter((task) => !q || task.name.toLowerCase().includes(q) || task.url.toLowerCase().includes(q))
    .sort((a,b) => b.created_at - a.created_at);
});

export function requestDelete(id = store.selected) {
  const task = store.tasks.find((v) => v.id === id);
  if (!task) return;
  store.deleteFile = false;
  store.deleteConfirm = { show: true, id, name: task.name };
}
export function cancelDelete() { store.deleteConfirm.show = false; }
export async function confirmDelete() {
  const { id } = store.deleteConfirm;
  const deleteFile = store.deleteFile;
  store.deleteConfirm.show = false;
  if (!id) return;
  await call('delete_task', { id, deleteFile });
  store.selected = null;
  setNotice(t(deleteFile ? 'notice.deletedFile' : 'notice.deleted'));
  await refresh();
}

export async function applyAction(action, id = store.selected) {
  store.contextMenu.show = false;
  switch (action) {
    case 'new': store.showNewDownload = true; return;
    case 'about': store.showAbout = true; return;
    case 'focus-search': document.getElementById('search-input')?.focus(); return;
    case 'theme-light': setTheme('light'); return;
    case 'theme-dark': setTheme('dark'); return;
    case 'theme-system': setTheme('system'); return;
    case 'toggle-theme': toggleTheme(); return;
    case 'lang-en': case 'lang-zhCN': case 'lang-zhTW': case 'lang-auto': {
      setLocale({ 'lang-en':'en', 'lang-zhCN':'zh-CN', 'lang-zhTW':'zh-TW', 'lang-auto':'auto' }[action]);
      return;
    }
    case 'hide-window': await call('hide_window'); return;
    case 'quit-app': await call('quit_app'); return;
    case 'select-all': setNotice(t('notice.single')); return;
    case 'delete-selected': requestDelete(id); return;
    case 'start-selected': if (id) await call('resume_task', { id }); break;
    case 'pause-selected': if (id) await call('pause_task', { id }); break;
    case 'retry-selected': if (id) await call('retry_task', { id }); break;
    case 'start-all': await call('start_all'); break;
    case 'pause-all': await call('pause_all'); break;
    case 'clear-completed': await call('clear_completed'); break;
    case 'open-dir': await call('reveal_task', { id: '' }); break;
    case 'open-selected-dir': if (id) await call('reveal_task', { id }); break;
    case 'open-file': if (id) await call('open_task', { id }); break;
    default: return;
  }
  setNotice(t('notice.done'));
  await refresh();
}

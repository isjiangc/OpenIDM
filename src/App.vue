<script setup>
import { onMounted, onBeforeUnmount, watch, computed } from 'vue';
import MenuBar from './components/MenuBar.vue';
import ToolBar from './components/ToolBar.vue';
import SideBar from './components/SideBar.vue';
import TaskList from './components/TaskList.vue';
import SpeedChart from './components/SpeedChart.vue';
import StatusBar from './components/StatusBar.vue';
import Dialogs from './components/Dialogs.vue';
import ContextMenu from './components/ContextMenu.vue';
import appIcon from './assets/openidm-icon.png';
import { listen } from '@tauri-apps/api/event';
import { store, call, refresh, toggleTheme, t, locale, setLocale, cancelDelete } from './store/downloader';
import { LOCALE_NAMES } from './i18n';

const langOptions = computed(() => [
  { mode: 'en', label: LOCALE_NAMES.en },
  { mode: 'zh-CN', label: LOCALE_NAMES['zh-CN'] },
  { mode: 'zh-TW', label: LOCALE_NAMES['zh-TW'] },
  { mode: 'auto', label: t('lang.auto') },
]);
const langDisplay = computed(() => langOptions.value.find((o) => o.mode === locale.mode)?.label || 'English');
function chooseLang(mode) {
  store.langMenu = false;
  setLocale(mode);
}

let timer = null;
let unlistenTheme = null;
function onGlobalClick(event) {
  if (!event.target.closest('.menubar')) document.querySelectorAll('.menu.open').forEach((el) => el.classList.remove('open'));
  if (!event.target.closest('.lang-switch')) store.langMenu = false;
  if (!event.target.closest('#context-menu')) store.contextMenu.show = false;
}
function onKeydown(event) {
  if (event.key === 'Escape') {
    store.showNewDownload = false; store.showAbout = false; store.contextMenu.show = false; store.langMenu = false;
    cancelDelete();
    document.querySelectorAll('.menu.open').forEach((el) => el.classList.remove('open'));
  }
  if (event.ctrlKey && event.key.toLowerCase() === 'n') { event.preventDefault(); store.showNewDownload = true; }
  if (event.ctrlKey && event.key.toLowerCase() === 'd') { event.preventDefault(); toggleTheme(); }
}
async function syncLocale(lang) {
  try { await call('set_locale', { locale: lang }); } catch (_) {}
}
onMounted(async () => {
  document.addEventListener('click', onGlobalClick);
  document.addEventListener('keydown', onKeydown);
  unlistenTheme = await listen('toggle-theme', () => toggleTheme());
  await syncLocale(locale.lang);
  try { store.downloadDir = await call('download_dir'); } catch (_) {}
  await refresh();
  timer = setInterval(() => refresh(), 300);
});
watch(() => locale.lang, syncLocale);
onBeforeUnmount(() => {
  clearInterval(timer);
  unlistenTheme?.();
  document.removeEventListener('click', onGlobalClick);
  document.removeEventListener('keydown', onKeydown);
});
</script>
<template>
  <div class="app">
    <div class="titlebar">
      <div class="titlebar-left">
        <img class="app-mark" :src="appIcon" alt="" /><span class="app-name">OpenIDM</span><span class="app-sub">{{ t('app.sub') }}</span>
      </div>
      <div class="titlebar-right">
        <span :title="store.downloadDir">{{ store.downloadDir ? t('titlebar.defaultDir', { dir: store.downloadDir }) : '' }}</span>
        <div class="lang-switch" :class="{ open: store.langMenu }">
          <button class="lang-select" :title="t('lang.title')" :aria-label="t('lang.label')" @click.stop="store.langMenu = !store.langMenu">
            <span>{{ langDisplay }}</span><span class="caret">▼</span>
          </button>
          <div class="lang-popup">
            <button v-for="opt in langOptions" :key="opt.mode" :class="{ active: locale.mode === opt.mode }" @click="chooseLang(opt.mode)">
              <span v-if="locale.mode === opt.mode" class="check">✓</span><span>{{ opt.label }}</span>
            </button>
          </div>
        </div>
        <button class="theme-toggle" :title="store.dark ? t('theme.toLight') : t('theme.toDark')" @click="toggleTheme">{{ store.dark ? t('theme.buttonLight') : t('theme.buttonDark') }}</button>
      </div>
    </div>
    <MenuBar />
    <ToolBar />
    <div class="main">
      <SideBar />
      <section class="content">
        <div class="searchbar">
          <label for="search-input">{{ t('search.label') }}</label>
          <input id="search-input" v-model="store.search" type="text" :placeholder="t('search.placeholder')" autocomplete="off" />
          <span>{{ t('search.count', { n: store.tasks.length }) }}</span>
        </div>
        <TaskList />
        <SpeedChart />
      </section>
    </div>
    <StatusBar />
    <ContextMenu />
    <Dialogs />
  </div>
</template>

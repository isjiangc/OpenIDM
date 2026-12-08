<script setup>
import { computed } from 'vue';
import { applyAction, store, t, locale } from '../store/downloader';
const menus = computed(() => [
  { key: 'file', label: t('menu.file'), items: [
    {action:'new',label:t('menu.new'),shortcut:'Ctrl+N'}, {action:'clear-completed',label:t('menu.clearCompleted')}, {sep:true},
    {action:'hide-window',label:t('menu.hideWindow')}, {action:'quit-app',label:t('menu.quit')}, {sep:true},
    {action:'about',label:t('menu.about')} ] },
  { key: 'edit', label: t('menu.edit'), items: [ {action:'select-all',label:t('menu.selectAll')}, {action:'focus-search',label:t('menu.focusSearch')} ] },
  { key: 'task', label: t('menu.task'), items: [
    {action:'start-selected',label:t('menu.startSelected')}, {action:'pause-selected',label:t('menu.pauseSelected')},
    {action:'delete-selected',label:t('menu.deleteSelected')}, {action:'retry-selected',label:t('menu.retrySelected')}, {sep:true},
    {action:'start-all',label:t('menu.startAll')}, {action:'pause-all',label:t('menu.pauseAll')} ] },
  { key: 'view', label: t('menu.view'), items: [
    {action:'theme-light',label:t('menu.themeLight'),check: store.theme === 'light'},
    {action:'theme-dark',label:t('menu.themeDark'),check: store.theme === 'dark'},
    {action:'theme-system',label:t('menu.themeSystem'),check: store.theme === 'system'},
    {sep:true}, {action:'toggle-theme',label:t('menu.toggleTheme'),shortcut:'Ctrl+D'},
    {sep:true},
    {action:'lang-en',label:'English',check: locale.mode === 'en',center:true},
    {action:'lang-zhCN',label:'简体中文',check: locale.mode === 'zh-CN',center:true},
    {action:'lang-zhTW',label:'繁體中文',check: locale.mode === 'zh-TW',center:true},
    {action:'lang-auto',label:t('lang.auto'),check: locale.mode === 'auto',center:true},
  ] },
  { key: 'tools', label: t('menu.tools'), items: [
    {action:'open-dir',label:t('menu.openDir')}, {action:'open-selected-dir',label:t('menu.openSelectedDir')},
    {action:'open-file',label:t('menu.openFile')} ] },
  { key: 'help', label: t('menu.help'), items: [ {action:'about',label:t('menu.about')} ] },
]);
function openMenu(index) {
  const current = document.querySelector('.menu.open');
  const next = document.querySelectorAll('.menu')[index];
  if (current === next) { current?.classList.remove('open'); return; }
  current?.classList.remove('open');
  next?.classList.add('open');
}
function onItemClick(action) {
  document.querySelectorAll('.menu.open').forEach((el) => el.classList.remove('open'));
  applyAction(action);
}
</script>
<template>
  <div class="menubar" @click.stop>
    <div v-for="(menu, index) in menus" :key="menu.key" class="menu">
      <button class="menu-label" @click="openMenu(index)">{{ menu.label }}</button>
      <div class="menu-popup">
        <template v-for="(item, i) in menu.items" :key="i">
          <div v-if="item.sep" class="menu-sep"></div>
          <button v-else :class="{ centered: item.center }" @click="onItemClick(item.action)">{{ item.label }} <span v-if="item.shortcut">{{ item.shortcut }}</span><span v-else-if="item.check" class="checked">✓</span></button>
        </template>
      </div>
    </div>
  </div>
</template>

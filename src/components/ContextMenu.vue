<script setup>
import { computed } from 'vue';
import { store, applyAction, t } from '../store/downloader';
const items = computed(() => [
  {action:'start-selected',label:t('ctx.start')}, {action:'pause-selected',label:t('ctx.pause')},
  {action:'retry-selected',label:t('ctx.retry')}, {action:'open-file',label:t('ctx.openFile')},
  {action:'open-selected-dir',label:t('ctx.openDir')}, {action:'delete-selected',label:t('ctx.delete')},
]);
function select(action) { applyAction(action, store.contextMenu.id); store.contextMenu.show = false; }
</script>
<template>
  <div v-if="store.contextMenu.show" class="context-menu show" :style="{ left: `${store.contextMenu.x}px`, top: `${store.contextMenu.y}px` }">
    <button v-for="item in items" :key="item.action" @click="select(item.action)">{{ item.label }}</button>
  </div>
</template>

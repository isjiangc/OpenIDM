<script setup>
import { computed } from 'vue';
import { applyAction, t } from '../store/downloader';
const tools = computed(() => [
  {action:'new',label:t('tool.new'),title:t('menu.new'),primary:true}, {sep:true},
  {action:'start-selected',label:t('tool.start'),title:t('ctx.start')}, {action:'pause-selected',label:t('tool.pause'),title:t('ctx.pause')},
  {action:'delete-selected',label:t('tool.delete'),title:t('ctx.delete')}, {sep:true},
  {action:'start-all',label:t('tool.startAll'),title:t('menu.startAll')}, {action:'pause-all',label:t('tool.pauseAll'),title:t('menu.pauseAll')},
  {action:'clear-completed',label:t('tool.clearCompleted'),title:t('menu.clearCompleted')}, {sep:true},
  {action:'open-dir',label:t('tool.openDir'),title:t('menu.openDir')},
]);
</script>
<template>
  <div class="toolbar">
    <template v-for="(tool, index) in tools" :key="index">
      <span v-if="tool.sep" class="tool-sep"></span>
      <button v-else class="tool" :class="{ primary: tool.primary }" :title="tool.title" @click="applyAction(tool.action)">{{ tool.label }}</button>
    </template>
  </div>
</template>

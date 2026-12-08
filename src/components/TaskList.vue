<script setup>
import { store, visibleTasks, applyAction, downloaded, progress, formatBytes, formatSpeed, formatEta, statusLabel, t } from '../store/downloader';
function select(row) { store.selected = row.id; }
function open(row) { store.selected = row.id; applyAction(row.status === 'COMPLETED' ? 'open-file' : 'start-selected'); }
function showMenu(event, row) {
  event.preventDefault();
  store.selected = row.id;
  store.contextMenu = { show: true, x: Math.min(event.clientX, window.innerWidth - 190), y: Math.min(event.clientY, window.innerHeight - 210), id: row.id };
}
</script>
<template>
  <div class="table-wrap">
    <div class="table-head">
      <div class="col name">{{ t('col.name') }}</div><div class="col size">{{ t('col.size') }}</div><div class="col progress">{{ t('col.progress') }}</div>
      <div class="col speed">{{ t('col.speed') }}</div><div class="col eta">{{ t('col.eta') }}</div><div class="col status">{{ t('col.status') }}</div>
    </div>
    <div class="table-body">
      <div v-if="visibleTasks.length === 0" class="empty">{{ t('table.empty') }}</div>
      <div v-for="task in visibleTasks" :key="task.id" class="task-row" :class="{ selected: store.selected === task.id }"
           @click="select(task)" @dblclick="open(task)" @contextmenu="showMenu($event, task)">
        <div class="col name"><div class="file-cell"><div class="file-name">{{ task.name }}</div><div class="file-url">{{ task.url }}</div></div></div>
        <div class="col size">{{ task.total ? formatBytes(task.total) : formatBytes(downloaded(task)) }}</div>
        <div class="col progress">
          <div class="bar" :class="{ completed: task.status === 'COMPLETED', failed: task.status === 'FAILED', paused: ['PAUSED','QUEUED'].includes(task.status), indeterminate: task.status === 'DOWNLOADING' && !task.total }">
            <i :style="task.total ? { width: `${Math.round(progress(task) * 100)}%` } : null"></i>
          </div>
          <span class="pct">{{ task.total ? `${Math.round(progress(task) * 100)}%` : t('progress.probing') }}</span>
        </div>
        <div class="col speed">{{ formatSpeed(task.speed) }}</div>
        <div class="col eta">{{ formatEta(task) }}</div>
        <div class="col status" :class="`status-${task.status.toLowerCase()}`">{{ statusLabel(task.status) }}</div>
      </div>
    </div>
  </div>
</template>

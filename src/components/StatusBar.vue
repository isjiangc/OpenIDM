<script setup>
import { store, counts, totalSpeed, formatSpeed, t } from '../store/downloader';
</script>
<template>
  <div class="statusbar">
    <span>{{ t('statusbar.total') }}：{{ formatSpeed(totalSpeed) }}</span>
    <span>{{ t('statusbar.active') }}：{{ counts.active }}</span>
    <span>{{ t('statusbar.completed') }}：{{ counts.completed }}</span>
    <span id="notice">{{ store.notice || t('notice.ready') }}</span>
  </div>
</template>

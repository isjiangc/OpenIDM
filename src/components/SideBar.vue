<script setup>
import { computed } from 'vue';
import { store, counts, t } from '../store/downloader';
const items = computed(() => [
  {category:'all',label:t('side.all'),key:'all'}, {category:'active',label:t('side.active'),key:'active'},
  {category:'completed',label:t('side.completed'),key:'completed'}, {category:'failed',label:t('side.failed'),key:'failed'},
]);
</script>
<template>
  <aside class="sidebar">
    <div class="side-title">{{ t('side.title') }}</div>
    <button v-for="item in items" :key="item.category" class="side-item" :class="{ active: store.category === item.category }" @click="store.category = item.category">
      {{ item.label }} <span>{{ counts[item.key] }}</span>
    </button>
    <div class="side-note">
      <div class="side-note-title">OpenIDM 0.1</div>
      <div>Rust + Tauri + Vue</div>
      <div>{{ t('side.multithread') }}</div>
    </div>
  </aside>
</template>

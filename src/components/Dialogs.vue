<script setup>
import { ref, watch, nextTick } from 'vue';
import { store, call, setNotice, refresh, t, cancelDelete, confirmDelete } from '../store/downloader';

const url = ref('');
const name = ref('');
const connections = ref(8);
const urlInput = ref(null);

watch(() => store.showNewDownload, async (open) => {
  if (open) {
    url.value = ''; name.value = ''; connections.value = 8;
    await nextTick(); urlInput.value?.focus();
  }
});
function closeNew() { store.showNewDownload = false; }
async function submit() {
  const value = url.value.trim();
  if (!value) return;
  closeNew();
  try {
    await call('add_task', { url: value, name: name.value.trim() || null, connections: Number(connections.value) || 8 });
    setNotice(t('notice.added'));
    await refresh();
  } catch (_) {}
}
</script>
<template>
  <div v-if="store.showNewDownload" class="modal-overlay" @mousedown.self="closeNew">
    <form class="modal" @submit.prevent="submit">
      <div class="modal-head"><span>{{ t('dlg.newTitle') }}</span><button type="button" class="modal-close" @click="closeNew">×</button></div>
      <div class="modal-body">
        <div class="field"><label for="new-url">{{ t('dlg.url') }}</label><input id="new-url" ref="urlInput" v-model="url" type="text" :placeholder="t('dlg.urlPlaceholder')" autocomplete="off" /></div>
        <div class="field"><label for="new-name">{{ t('dlg.name') }}</label><input id="new-name" v-model="name" type="text" :placeholder="t('dlg.namePlaceholder')" autocomplete="off" /></div>
        <div class="field"><label for="new-connections">{{ t('dlg.connections') }}</label><input id="new-connections" v-model.number="connections" type="number" min="1" max="16" /><div class="hint">{{ t('dlg.hint') }}</div></div>
      </div>
      <div class="modal-foot"><button type="button" class="btn" @click="closeNew">{{ t('dlg.cancel') }}</button><button type="submit" class="btn primary">{{ t('dlg.start') }}</button></div>
    </form>
  </div>
  <div v-if="store.showAbout" class="modal-overlay" @mousedown.self="store.showAbout = false">
    <div class="modal">
      <div class="modal-head"><span>{{ t('about.title') }}</span><button class="modal-close" @click="store.showAbout = false">×</button></div>
      <div class="modal-body">
        <p>{{ t('about.line1') }}</p>
        <p>{{ t('about.line2') }}</p>
        <p>{{ t('about.line3') }}</p>
      </div>
      <div class="modal-foot"><button class="btn primary" @click="store.showAbout = false">{{ t('dlg.ok') }}</button></div>
    </div>
  </div>
  <div v-if="store.deleteConfirm.show" class="modal-overlay" @mousedown.self="cancelDelete">
    <form class="modal modal-small" @submit.prevent="confirmDelete">
      <div class="modal-head"><span>{{ t('delete.title') }}</span><button type="button" class="modal-close" @click="cancelDelete">×</button></div>
      <div class="modal-body">
        <p class="delete-message">{{ t('delete.message', { name: store.deleteConfirm.name }) }}</p>
        <label class="check-row" for="delete-file-check">
          <input id="delete-file-check" v-model="store.deleteFile" type="checkbox" /><span>{{ t('delete.checkbox') }}</span>
        </label>
        <p class="hint">{{ t('delete.hint') }}</p>
      </div>
      <div class="modal-foot">
        <button type="button" class="btn" @click="cancelDelete">{{ t('dlg.cancel') }}</button>
        <button type="submit" class="btn primary">{{ t('delete.confirm') }}</button>
      </div>
    </form>
  </div>
</template>

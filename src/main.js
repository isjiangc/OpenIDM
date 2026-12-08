import { createApp } from 'vue';
import App from './App.vue';
import './style.css';
import { applyTheme, initLocale } from './store/downloader';

initLocale();
applyTheme();
createApp(App).mount('#app');

<script setup>
import { ref, computed, onMounted, onBeforeUnmount, watch } from 'vue';
import { store, totalSpeed, selectedTask, formatSpeed, t } from '../store/downloader';

const canvas = ref(null);
const collapsed = ref(localStorage.getItem('openidm-chart-collapsed') === '1');
const chartNow = ref('0 KB/s');
const chartTaskSpeed = ref('0 KB/s');
const samplesTotal = [];
const samplesTask = [];
const CAPACITY = 120;
let ctx = null;
let timer = null;

const panelStyle = computed(() => collapsed.value
  ? { flex: '0 0 28px', height: '28px', minHeight: '28px', maxHeight: '28px' }
  : null);

function toggle() {
  collapsed.value = !collapsed.value;
  localStorage.setItem('openidm-chart-collapsed', collapsed.value ? '1' : '0');
  if (!collapsed.value) requestAnimationFrame(draw);
}

function niceCeil(value) {
  if (value <= 0) return 1024;
  const exp = Math.floor(Math.log10(value));
  const pow = Math.pow(10, exp);
  const n = value / pow;
  return (n <= 1 ? 1 : n <= 2 ? 2 : n <= 5 ? 5 : 10) * pow;
}
function formatShortBytes(bytes) {
  const units = ['B','KB','MB','GB','TB'];
  let value = Number(bytes) || 0, unit = 0;
  while (value >= 1024 && unit < units.length - 1) { value /= 1024; unit++; }
  return unit === 0 ? String(Math.round(value)) : `${value >= 10 ? Math.round(value) : value.toFixed(1)}${units[unit]}`;
}

function palette() {
  const css = getComputedStyle(document.documentElement);
  const v = (name) => css.getPropertyValue(name).trim();
  return {
    bg: v('--chart-bg'), grid: v('--chart-grid'), axis: v('--chart-axis'),
    line: v('--chart-line'), fillTop: v('--chart-fill-top'),
    fillBottom: v('--chart-fill-bottom'), task: v('--chart-task'),
  };
}

function draw() {
  const cv = canvas.value;
  if (!cv || collapsed.value) return;
  if (!ctx) ctx = cv.getContext('2d');
  const colors = palette();
  const dpr = window.devicePixelRatio || 1;
  const w = cv.clientWidth, h = cv.clientHeight;
  if (!w || !h) return;
  if (cv.width !== Math.round(w * dpr) || cv.height !== Math.round(h * dpr)) {
    cv.width = Math.round(w * dpr); cv.height = Math.round(h * dpr);
  }
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  ctx.clearRect(0, 0, w, h);
  ctx.fillStyle = colors.bg; ctx.fillRect(0, 0, w, h);

  const padL = 52, padR = 10, padT = 6, padB = 14;
  const plotW = w - padL - padR, plotH = h - padT - padB;
  if (plotW <= 0 || plotH <= 0) return;
  const max = niceCeil(Math.max(1024, ...samplesTotal, ...samplesTask) * 1.1);
  ctx.strokeStyle = colors.grid; ctx.lineWidth = 1;
  ctx.font = '10px "Segoe UI", sans-serif'; ctx.fillStyle = colors.axis;
  ctx.textAlign = 'right'; ctx.textBaseline = 'middle';
  for (let i = 0; i <= 4; i++) {
    const y = Math.round(padT + plotH * i / 4) + 0.5;
    ctx.beginPath(); ctx.moveTo(padL, y); ctx.lineTo(padL + plotW, y); ctx.stroke();
    ctx.fillText(formatShortBytes(max * (4 - i) / 4), padL - 6, y);
  }
  for (let i = 0; i <= 10; i++) {
    const x = Math.round(padL + plotW * i / 10) + 0.5;
    ctx.beginPath(); ctx.moveTo(x, padT); ctx.lineTo(x, padT + plotH); ctx.stroke();
  }
  const xAt = (i) => padL + plotW * i / (CAPACITY - 1);
  const yAt = (v) => padT + plotH - (Math.min(v, max) / max) * plotH;
  if (samplesTotal.length > 1) {
    ctx.beginPath(); ctx.moveTo(xAt(0), padT + plotH);
    samplesTotal.forEach((v,i) => ctx.lineTo(xAt(i), yAt(v)));
    ctx.lineTo(xAt(samplesTotal.length - 1), padT + plotH); ctx.closePath();
    const grad = ctx.createLinearGradient(0, padT, 0, padT + plotH);
    grad.addColorStop(0, colors.fillTop); grad.addColorStop(1, colors.fillBottom);
    ctx.fillStyle = grad; ctx.fill();
    ctx.beginPath();
    samplesTotal.forEach((v,i) => i ? ctx.lineTo(xAt(i), yAt(v)) : ctx.moveTo(xAt(i), yAt(v)));
    ctx.strokeStyle = colors.line; ctx.lineWidth = 1.6; ctx.stroke();
  }
  if (store.selected && samplesTask.length > 1) {
    ctx.beginPath();
    samplesTask.forEach((v,i) => i ? ctx.lineTo(xAt(i), yAt(v)) : ctx.moveTo(xAt(i), yAt(v)));
    ctx.strokeStyle = colors.task; ctx.lineWidth = 1.2; ctx.setLineDash([4,3]); ctx.stroke(); ctx.setLineDash([]);
  }
}
function sample() {
  const taskSpeed = selectedTask.value && selectedTask.value.status === 'DOWNLOADING' ? Number(selectedTask.value.speed) || 0 : 0;
  samplesTotal.push(totalSpeed.value); samplesTask.push(taskSpeed);
  if (samplesTotal.length > CAPACITY) samplesTotal.shift();
  if (samplesTask.length > CAPACITY) samplesTask.shift();
  chartNow.value = formatSpeed(totalSpeed.value);
  chartTaskSpeed.value = formatSpeed(taskSpeed);
  if (!collapsed.value) draw();
}
onMounted(() => { timer = setInterval(sample, 300); window.addEventListener('resize', draw); });
onBeforeUnmount(() => { clearInterval(timer); window.removeEventListener('resize', draw); });
watch(() => store.selected, () => { samplesTask.length = 0; });
watch(() => store.dark, () => requestAnimationFrame(draw));
</script>
<template>
  <div class="speed-panel" :style="panelStyle">
    <div class="speed-panel-head">
      <span>{{ t('chart.title') }} <span class="chart-hint">{{ t('chart.hint') }}</span></span>
      <span class="chart-legends">
        <span class="chart-legend-total">{{ t('chart.total') }} <b id="chart-now">{{ chartNow }}</b></span>
        <span class="chart-legend-task">{{ t('chart.selected') }} <b id="chart-task-speed">{{ chartTaskSpeed }}</b></span>
        <button class="chart-toggle" :title="collapsed ? t('chart.expandTitle') : t('chart.collapseTitle')" @click="toggle">{{ collapsed ? t('chart.expand') : t('chart.collapse') }}</button>
      </span>
    </div>
    <div v-show="!collapsed" class="speed-panel-canvas"><canvas ref="canvas" id="speed-chart"></canvas></div>
  </div>
</template>

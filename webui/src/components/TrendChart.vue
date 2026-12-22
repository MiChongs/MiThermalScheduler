<script setup>
// 温度趋势：温控传感器与 CPU 两条折线，按住可查看任一时刻的读数
import { computed, ref } from 'vue';
import { fmtT } from '../labels.js';

const props = defineProps({ points: { type: Array, required: true } });
const W = 320;
const H = 96;
const SERIES = [
  { key: 'cpu', name: 'CPU', cls: 's-cpu' },
  { key: 'board', name: '温控传感器', cls: 's-board' },
];

const box = ref(null);
const cursor = ref(-1);
const n = computed(() => props.points.length);
const range = computed(() => {
  const all = props.points.flatMap((p) => [p.board, p.cpu]).filter(Number.isFinite);
  const lo = Math.floor(Math.min(...all) - 1);
  const hi = Math.ceil(Math.max(...all) + 1);
  return { lo, hi };
});
const x = (i) => (i / (n.value - 1)) * W;
const y = (v) => H - ((v - range.value.lo) / (range.value.hi - range.value.lo)) * H;
const line = (key) => props.points.map((p, i) => (Number.isFinite(p[key]) ? `${x(i).toFixed(1)},${y(p[key]).toFixed(1)}` : '')).filter(Boolean).join(' ');

const shown = computed(() => props.points[cursor.value] ?? props.points.at(-1));
const span = computed(() => Math.round((props.points.at(-1).t - props.points[0].t) / 1000));
const ago = (t) => Math.round((props.points.at(-1).t - t) / 1000);
function move(e) {
  const r = box.value.getBoundingClientRect();
  cursor.value = Math.min(n.value - 1, Math.max(0, Math.round(((e.clientX - r.left) / r.width) * (n.value - 1))));
}
const fmtAgo = (s) => (s >= 60 ? `${Math.floor(s / 60)} 分 ${s % 60} 秒前` : `${s} 秒前`);
</script>

<template>
  <div v-if="n < 2" class="chart-empty">正在采集数据…</div>
  <div v-else class="chart">
    <div class="chart-legend">
      <span v-for="s in SERIES" :key="s.key"><i :class="s.cls" />{{ s.name }} <b>{{ fmtT(shown[s.key]) }}°C</b></span>
      <em>{{ cursor >= 0 && ago(shown.t) ? fmtAgo(ago(shown.t)) : '当前' }}</em>
    </div>
    <div class="chart-plot">
      <div
        ref="box"
        class="chart-box"
        role="img"
        :aria-label="`温度趋势，当前温控传感器 ${fmtT(points.at(-1).board)}°C，CPU ${fmtT(points.at(-1).cpu)}°C`"
        @pointerdown="move"
        @pointermove="move"
        @pointerleave="cursor = -1"
        @pointercancel="cursor = -1"
        @pointerup="$event.pointerType !== 'mouse' && (cursor = -1)"
      >
        <svg :viewBox="`0 0 ${W} ${H}`" preserveAspectRatio="none">
          <line v-for="g in [0, H / 2, H]" :key="g" class="grid" x1="0" :x2="W" :y1="g" :y2="g" />
          <line v-if="cursor >= 0" class="cross" :x1="x(cursor)" :x2="x(cursor)" y1="0" :y2="H" />
          <polyline v-for="s in SERIES" :key="s.key" :class="s.cls" :points="line(s.key)" />
        </svg>
        <template v-if="cursor >= 0">
          <span v-for="s in SERIES.filter((k) => Number.isFinite(shown[k.key]))" :key="s.key" class="dot" :class="s.cls" :style="{ left: `${(x(cursor) / W) * 100}%`, top: `${(y(shown[s.key]) / H) * 100}%` }" />
        </template>
      </div>
      <div class="chart-axis"><span>{{ range.hi }}°</span><span>{{ (range.hi + range.lo) / 2 }}°</span><span>{{ range.lo }}°</span></div>
    </div>
    <div class="chart-foot"><span>{{ span >= 60 ? `${Math.round(span / 60)} 分钟前` : `${span} 秒前` }}</span><span>现在</span></div>
  </div>
</template>

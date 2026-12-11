<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The sparkline: a line with its area over the last runs; each point has a tooltip (tips). -->
<script setup lang="ts">
import { computed } from 'vue'

const p = defineProps<{ vals: number[]; label: string; tips?: string[] | undefined }>()
const W = 240
const H = 56
const geo = computed(() => {
  const lo = Math.min(...p.vals) - 2
  const hi = Math.max(...p.vals) + 2
  const x = (i: number): number => 4 + i * (W - 8) / Math.max(1, p.vals.length - 1)
  const y = (v: number): number => H - 6 - (v - lo) / (hi - lo) * (H - 12)
  const pts = p.vals.map((v, i) => `${x(i).toFixed(1)},${y(v).toFixed(1)}`).join(' ')
  return {
    pts,
    area: `${x(0)},${H} ${pts} ${x(p.vals.length - 1)},${H}`,
    dots: p.vals.map((v, i) => ({ left: `${(x(i) / W * 100).toFixed(2)}%`, top: `${(y(v) / H * 100).toFixed(2)}%` })),
  }
})
</script>

<template>
  <div v-if="vals.length > 1" class="ui-spark">
    <svg class="ui-spark-svg" :viewBox="`0 0 ${W} ${H}`" preserveAspectRatio="none" :aria-label="label">
      <polygon class="ui-spark-area" :points="geo.area" /><polyline class="ui-spark-line" :points="geo.pts" vector-effect="non-scaling-stroke" />
    </svg>
    <div v-if="tips" class="ui-spark-dots">
      <button
        v-for="(d, i) in geo.dots" :key="i" type="button" class="ui-spark-dot" :style="d" :data-tip="tips[i]" :aria-label="tips[i]"
      />
    </div>
  </div>
</template>

<style>
.ui-spark {
  position: relative;
  flex: 1 1 220px;
  min-width: 160px;
  height: 56px;
}

.ui-spark-svg {
  position: absolute;
  inset: 0;
  min-width: 160px;
  flex: none;
  width: 100%;
  height: 100%;
}

.ui-spark-line {
  fill: none;
  stroke: var(--accent);
  stroke-linecap: round;
  stroke-linejoin: round;
  stroke-width: 2;
  vector-effect: non-scaling-stroke;
}

.ui-spark-area {
  fill: var(--ui-tint-spark);
  stroke: none;
}

/* a point of the line: a round target that shows when it is looked at, for its tip */
.ui-spark-dots {
  position: absolute;
  inset: 0;
}

.ui-spark-dot {
  position: absolute;
  width: 14px;
  height: 14px;
  margin: -7px 0 0 -7px;
  padding: 0;
  border-radius: 50%;
  background: transparent;

  &:hover,
  &:focus-visible {
    background: var(--accent);
    box-shadow: 0 0 0 3px var(--ui-mark);
    outline: none;
  }
}
</style>

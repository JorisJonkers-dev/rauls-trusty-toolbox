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
  <div v-if="vals.length > 1" class="spw">
    <svg class="spark" :viewBox="`0 0 ${W} ${H}`" preserveAspectRatio="none" :aria-label="label">
      <polygon class="area" :points="geo.area" /><polyline class="ln" :points="geo.pts" vector-effect="non-scaling-stroke" />
    </svg>
    <div v-if="tips" class="sdots">
      <button
        v-for="(d, i) in geo.dots" :key="i" type="button" class="sd" :style="d" :data-tip="tips[i]" :aria-label="tips[i]"
      />
    </div>
  </div>
</template>

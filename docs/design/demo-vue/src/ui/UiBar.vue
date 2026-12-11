<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's progress bar, the one bar everything draws: plain (p 0..1 with tone warn | err | ind) or segments (segs
     in a total, for a group header or a job). -->
<script setup lang="ts">
import type { BarSeg } from './types'
import { computed } from 'vue'

const p = withDefaults(defineProps<{
  p?: number | undefined
  tone?: '' | 'warn' | 'err' | 'ind' | undefined
  segs?: BarSeg[] | undefined
  total?: number | undefined
  incomplete?: boolean | undefined
}>(), { p: 0, tone: '' })
const KIND: Record<string, string> = { skip: 'hitch', done: 'ok' }
const model = computed(() => {
  if (p.segs) {
    const T = Math.max(1, p.total ?? 100)
    return {
      T,
      segs: p.segs,
      n: p.segs.filter((s) => s[0] !== 'miss').reduce((a, s) => a + s[1], 0),
    }
  }
  const k = p.tone === 'err'
    ? 'fail'
    : p.tone === 'warn'
      ? 'skip'
      : 'ready'
  const v = Math.max(2, Math.round(p.p * 100))
  return {
    T: 100,
    segs: [
      [k, v],
    ] satisfies BarSeg[],
    n: v,
  }
})
const parts = computed(() => model.value.segs.filter((s) => s[1] > 0).map(([k, v, l]) => ({
  cls: `s-${KIND[k] ?? k}`,
  width: `${Math.max(v / model.value.T * 100, 0.6).toFixed(2)}%`,
  title: l
    ? `${l}: ${v}`
    : '',
})))
</script>

<template>
  <div
    class="pb seg" :class="{ incomplete, ind: tone === 'ind' }" role="progressbar" aria-valuemin="0"
    :aria-valuemax="model.T" :aria-valuenow="model.n"
  >
    <i v-if="tone === 'ind'" />
    <template v-else>
      <i v-for="(s, n) in parts" :key="n" :class="s.cls" :style="{ width: s.width }" :title="s.title" />
    </template>
  </div>
</template>

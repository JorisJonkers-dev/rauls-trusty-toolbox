<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's time bar: a label over the bar, then one line with the left text, the percent in the middle and the right
     text; a legend when some were skipped or failed, and counts under it. The texts come from the caller (time.ts). -->
<script setup lang="ts">
import type { TimeBar } from './types'
import { computed } from 'vue'
import UiBar from './UiBar.vue'
import UiIcon from './UiIcon.vue'

const p = defineProps<TimeBar>()
const T = computed(() => Math.max(1, p.total ?? 100))
const segs = computed(() => p.segs ?? [])
const done = computed(() => segs.value.filter((s) => s[0] !== 'miss').reduce((a, s) => a + s[1], 0))
const centre = computed(() => p.centre ?? `${p.pct ?? Math.round(done.value / T.value * 100)} %`)
const skipped = computed(() => segs.value.find((s) => s[0] === 'skip' || s[0] === 'hitch')?.[1] ?? 0)
const failed = computed(() => segs.value.find((s) => s[0] === 'fail')?.[1] ?? 0)
</script>

<template>
  <div class="jp xbar">
    <div v-if="label" class="jps">{{ label }}</div>
    <UiBar :segs="segs" :total="T" :incomplete="incomplete" :tone="ind ? 'ind' : ''" />
    <div v-if="left || centre || right" class="jpr">
      <span class="jpt jl">{{ left }}</span><b class="jpp">{{ centre }}</b><span class="jpt jr">{{ right }}</span>
    </div>
    <div v-if="(skipped && skipLabel !== '') || failed" class="xlg">
      <span v-if="skipped && skipLabel !== ''"><i class="sw-warn" />{{ skipLabel ?? 'skipped' }} {{ skipped }}</span>
      <span v-if="failed"><i class="sw-err" />failed {{ failed }}</span>
    </div>
    <div v-if="counts" class="jpn">
      <span v-for="([i, c, l, k], n) in counts" :key="n" :class="k">
        <UiIcon :name="i" :size="14" /> <b>{{ c }}</b> {{ l }}
      </span>
    </div>
  </div>
</template>

<style>
.xlg {
  .sw-warn {
    background: var(--warn);
  }

  .sw-err {
    background: var(--err);
  }
}
</style>

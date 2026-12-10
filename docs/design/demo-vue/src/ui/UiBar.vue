<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's progress bars, one builder each: plain (pbar, 0..1, tone warn | err | ind), segments (segbar, for a group
     header: [kind, count] with total) and the time bar (xbar: label, percent, elapsed and time left; kind download |
     install | build | time). -->
<script setup lang="ts">
import { computed } from 'vue'
import { G } from '../bridge'

const p = withDefaults(defineProps<{
  p?: number | undefined
  tone?: string | undefined
  segs?: [string, number][] | undefined
  total?: number | undefined
  time?: Record<string, unknown> | undefined
}>(), { p: 0, tone: '' })
const html = computed(() => p.time
  ? G.xbarHTML(p.time)
  : p.segs
    ? G.segbar(p.segs, p.total ?? 1)
    : G.pbar(p.p, p.tone))
</script>

<template>
<div class="ui-html" v-html="html" />
</template>

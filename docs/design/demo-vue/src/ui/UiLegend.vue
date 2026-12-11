<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The legend of a bar: each kind its icon, its count and its label. kind: ok | ready | dl | hand | fail | there | skip. -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

defineProps<{ items: [kind: keyof typeof LEG, count: number, label: string][] }>()
</script>

<script lang="ts">
const LEG = {
  ok: ['ok', 'okc'],
  ready: ['box', 'accc'],
  dl: ['dl', 'muted'],
  hand: ['hand', 'warnc'],
  fail: ['err', 'errc'],
  there: ['ok', 'infoc'],
  skip: ['warn', 'warnc'],
} as const
</script>

<template>
  <span class="clegend">
    <span v-for="[k, n, l] in items" :key="k" class="lg" :class="LEG[k][1]" :title="l">
      <UiIcon :name="LEG[k][0]" :size="15" /><b>{{ n }}</b><span class="muted">{{ l }}</span>
    </span>
  </span>
</template>

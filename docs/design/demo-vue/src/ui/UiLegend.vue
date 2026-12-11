<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The legend of a bar: each kind its icon, its count and its label. kind: ok | ready | dl | hand | fail | there | skip. -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

defineProps<{ items: [kind: keyof typeof LEG, count: number, label: string][] }>()
</script>

<script lang="ts">
const LEG = {
  ok: ['ok', 'ok'],
  ready: ['box', 'acc'],
  dl: ['dl', 'muted'],
  hand: ['hand', 'warn'],
  fail: ['err', 'err'],
  there: ['ok', 'muted'],
  skip: ['warn', 'warn'],
} as const
</script>

<template>
  <span class="ui-legend">
    <span v-for="[k, n, l] in items" :key="k" class="ui-legend-i" :class="`ui-legend-${LEG[k][1]}`" :title="l">
      <UiIcon :name="LEG[k][0]" :size="15" /><b>{{ n }}</b><span class="ui-legend-l">{{ l }}</span>
    </span>
  </span>
</template>

<style>
.ui-legend {
  display: flex;
  flex-wrap: wrap;
  gap: 16px;
  margin-top: 6px;
  color: var(--muted);
  font-size: 0.8rem;
}

.ui-legend-i {
  display: inline-flex;
  align-items: center;
  gap: var(--btn-ig);

  b {
    font-variant-numeric: tabular-nums;
  }

  &.ui-legend-ok {
    color: var(--ok);
  }

  &.ui-legend-acc {
    color: var(--accent);
  }

  &.ui-legend-muted {
    color: var(--muted);
  }

  &.ui-legend-warn {
    color: var(--warn);
  }

  &.ui-legend-err {
    color: var(--err);
  }
}

.ui-legend-l {
  color: var(--muted);
}
</style>

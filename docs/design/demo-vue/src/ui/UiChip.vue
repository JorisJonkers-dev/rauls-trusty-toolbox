<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's count chip: "X of Y verb" in its fixed slot (green when all, orange with warn, red with err), or a plain number. -->
<script setup lang="ts">
import { computed } from 'vue'

const p = defineProps<{
  x?: number | undefined
  of?: number | undefined
  verb?: string | undefined
  n?: number | string | undefined
  warn?: boolean | undefined
  err?: boolean | undefined
  title?: string | undefined
  /* label: a quiet pill with free text (142 GB free) */
  label?: string | undefined
}>()
const tone = computed(() => p.of === undefined
  ? ''
  : `gcnt ${p.err
    ? 'err'
    : p.warn
      ? 'warn'
      : p.of > 0 && (p.x ?? 0) >= p.of
        ? 'ok'
        : ''}`)
const text = computed(() => p.of === undefined
  ? String(p.n ?? '')
  : `${p.x ?? 0} of ${p.of} ${p.verb ?? ''}`)
</script>

<template>
<span v-if="label" class="chip" :title="title">{{ label }}</span>
<span v-else class="cnt" :class="tone" :title="title">{{ text }}</span>
</template>

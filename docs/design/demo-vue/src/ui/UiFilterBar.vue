<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's filter bar: search, filter chips, drop-down filters and the count, in that order. Drawn by its one builder,
     which also owns the list state of the key (search text, filter, sort). -->
<script setup lang="ts">
import { computed } from 'vue'
import { G, tick } from '../bridge'

const p = defineProps<{
  id: string
  ph?: string | undefined
  label?: string | undefined
  chips?: [string, string, number?][] | undefined
  sels?: [string, string, [string, string][]][] | undefined
  count?: [number, number] | undefined
  noun?: string | undefined
  search?: boolean | undefined
}>()
const html = computed(() => {
  tick()
  return G.fbar(p.id, {
    ...(p.ph
      ? { ph: p.ph }
      : {}),
    ...(p.label
      ? { label: p.label }
      : {}),
    ...(p.chips
      ? { chips: p.chips }
      : {}),
    ...(p.sels
      ? { sels: p.sels }
      : {}),
    ...(p.count
      ? { count: p.count }
      : {}),
    ...(p.noun
      ? { noun: p.noun }
      : {}),
    ...(p.search === false
      ? { search: false }
      : {}),
  })
})
</script>

<template>
<div class="ui-html" v-html="html" />
</template>

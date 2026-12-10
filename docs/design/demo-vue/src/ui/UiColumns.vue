<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's column header row: the sort lives here, each sortable column with its stacked ⌃⌄. rc: the row's grid, so
     the columns line up with the rows under it. -->
<script setup lang="ts">
import { computed } from 'vue'
import { G, tick } from '../bridge'
import UiIcon from './UiIcon.vue'

export interface Column { id?: string; label?: string; sort?: boolean }
const p = defineProps<{ id: string; cols: Column[]; rc?: string | undefined }>()
const s = computed(() => {
  tick()
  return G.fbGet(p.id)
})
function dir(c: Column): string {
  return s.value.s === c.id
    ? (s.value.d === 'desc'
        ? 'desc'
        : 'asc')
    : 'none'
}
function aria(c: Column): 'ascending' | 'descending' | 'none' {
  return dir(c) === 'desc'
    ? 'descending'
    : dir(c) === 'asc'
      ? 'ascending'
      : 'none'
}
</script>

<template>
  <div class="shead" :class="{ rc: !!rc }" role="row" :data-shead="id" :style="rc ? { '--rc': rc } : undefined">
    <template v-for="(c, i) in cols" :key="i">
      <span v-if="c.sort" class="shc" role="columnheader" :aria-sort="aria(c)">
        <button type="button" class="shb" data-act="fbSort" :data-arg="`${id}|${c.id}`" :data-k="`sh:${id}:${c.id}`">
          {{ c.label }}<span class="sarr" :data-d="dir(c)" aria-hidden="true"><UiIcon name="chevu" :size="10" /><UiIcon name="chevd" :size="10" /></span>
        </button>
      </span>
      <span v-else class="shc" role="columnheader">{{ c.label }}</span>
    </template>
  </div>
</template>

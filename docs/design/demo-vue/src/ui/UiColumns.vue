<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's column header row: the sort lives here, each sortable column with its stacked ⌃⌄; a click sorts
     ascending, then descending. v-model is the list's state. rc: the row's grid, so the columns line up with the rows. -->
<script setup lang="ts">
import type { ListState } from './types'
import UiIcon from './UiIcon.vue'

export interface Column { id?: string; label?: string; sort?: boolean }
defineProps<{ cols: Column[]; rc?: string | undefined }>()
const s = defineModel<ListState>({ required: true })
function dir(c: Column): 'asc' | 'desc' | 'none' {
  return s.value.s === c.id
    ? s.value.d
    : 'none'
}
const ARIA = { asc: 'ascending', desc: 'descending', none: 'none' } as const
function sort(c: Column): void {
  if (!c.id) return
  s.value = s.value.s === c.id
    ? {
        ...s.value,
        d: s.value.d === 'asc'
          ? 'desc'
          : 'asc',
      }
    : { ...s.value, s: c.id, d: 'asc' }
}
</script>

<template>
  <div class="shead" :class="{ rc: !!rc }" role="row" :style="rc ? { '--rc': rc } : undefined">
    <template v-for="(c, i) in cols" :key="i">
      <span v-if="c.sort" class="shc" role="columnheader" :aria-sort="ARIA[dir(c)]">
        <button type="button" class="shb" @click="sort(c)">
          {{ c.label }}<span class="sarr" :data-d="dir(c)" aria-hidden="true"><UiIcon name="chevu" :size="10" /><UiIcon name="chevd" :size="10" /></span>
        </button>
      </span>
      <span v-else class="shc" role="columnheader">{{ c.label }}</span>
    </template>
  </div>
</template>

<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's column header row: the sort lives here, each sortable column with its stacked ⌃⌄; a click sorts
     ascending, then descending. It uses the list's grid (parts, grid.ts), so each label sits over its column; cols names
     the label of each part: name, tags, meta0, meta1, bar, acts. v-model is the list's state. -->
<script setup lang="ts">
import type { RowParts } from './grid'
import type { ListState } from './types'
import { computed, inject } from 'vue'
import { ROW_PARTS, rowGrid } from './grid'
import UiIcon from './UiIcon.vue'

export interface Column { label: string; sort?: string | undefined }
const p = defineProps<{ cols: Record<string, Column>; parts?: RowParts | undefined }>()
const s = defineModel<ListState>({ required: true })
const fromGroup = inject(ROW_PARTS, null)
const g = computed(() => rowGrid(p.parts ?? fromGroup?.() ?? {}))
const cells = computed(() => Object.entries(p.cols).map(([part, c]) => {
  const m = /^meta(\d+)$/.exec(part)
  const col = m
    ? g.value.meta[Number(m[1])]
    : Object.entries(g.value.col).find(([k]) => k === part)?.[1]
  return { ...c, col: col ?? 0 }
}).filter((c) => c.col > 0))
function dir(c: Column): 'asc' | 'desc' | 'none' {
  return c.sort && s.value.s === c.sort
    ? s.value.d
    : 'none'
}
const ARIA = { asc: 'ascending', desc: 'descending', none: 'none' } as const
function sort(id: string): void {
  s.value = s.value.s === id
    ? {
        ...s.value,
        d: s.value.d === 'asc'
          ? 'desc'
          : 'asc',
      }
    : { ...s.value, s: id, d: 'asc' }
}
</script>

<template>
  <div class="shead rc" role="row" :style="{ '--rc': g.template }">
    <template v-for="c in cells" :key="c.col">
      <span v-if="c.sort" class="shc" role="columnheader" :aria-sort="ARIA[dir(c)]" :style="{ gridColumn: String(c.col) }">
        <button type="button" class="shb" @click="sort(c.sort)">
          {{ c.label }}<span class="sarr" :data-d="dir(c)" aria-hidden="true"><UiIcon name="chevu" :size="10" /><UiIcon name="chevd" :size="10" /></span>
        </button>
      </span>
      <span v-else class="shc" role="columnheader" :style="{ gridColumn: String(c.col) }">{{ c.label }}</span>
    </template>
  </div>
</template>

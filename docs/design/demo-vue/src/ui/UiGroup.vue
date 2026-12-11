<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The one group (approved A, the Installed group): a rounded container, a square header and its rows, square with
     dividers. parts is the grid of the list (grid.ts); the header and every row inside use it, so they line up:
     the handle in the grip column (grip: true drag, 'fixed' muted, false slot kept), the name from the number column to the
     name column, then #extra (a bar or a button) and the count chip (#chip) up to the switch column, the group switch or
     lock (#ctl) in the switch column, #menu in the menu column, the fold in the chev column.
     v-model:open folds it (open by default); the header's own controls never fold it. -->
<script setup lang="ts">
import type { RowParts } from './grid'
import { computed, provide } from 'vue'
import { ROW_PARTS, rowGrid } from './grid'
import UiIcon from './UiIcon.vue'

const p = withDefaults(defineProps<{
  title: string
  parts?: RowParts | undefined
  foldable?: boolean | undefined
  grip?: boolean | 'fixed' | undefined
}>(), { foldable: true, grip: false })
const open = defineModel<boolean | undefined>('open', { default: true })
/* the list's grid: the header always has a handle slot, and a fold column when it folds */
const parts = computed((): RowParts => ({
  ...(p.parts ?? {}),
  grip: true,
  chev: p.parts?.chev || p.foldable,
}))
/* without parts the rows keep their own grid, and the header only has its handle, name and fold */
if (p.parts) provide(ROW_PARTS, () => parts.value)
const g = computed(() => rowGrid(parts.value))
const nameFrom = computed(() => (g.value.col.grip ?? 0) + 1)
const nameTo = computed(() => (g.value.col.name ?? 1) + 1)
/* the middle runs from after the name to the first of switch, menu and fold */
const midTo = computed(() => Math.min(...[
  g.value.col.sw,
  g.value.col.menu,
  g.value.col.chev,
  g.value.count + 1,
].filter((x): x is number => !!x)))
const span = (a: number, b: number): { gridColumn: string } => ({ gridColumn: `${a} / ${b}` })
function one(c: number | undefined): { gridColumn: string } | undefined {
  return c
    ? {
        gridColumn: String(c),
      }
    : undefined
}
function fold(): void {
  if (p.foldable) open.value = !open.value
}
</script>

<template>
  <section class="sec grp ui-group" :class="{ shut: !open }">
    <div class="ui-gh" :class="{ click: foldable }" :style="{ '--rc': g.template }" @click="fold">
      <span
        class="grip" :class="{ fixed: grip === 'fixed', none: !grip }" :style="one(g.col.grip)"
        :title="grip === 'fixed' ? 'Fixed position' : grip ? 'Drag to move the group' : undefined"
      ><UiIcon name="grip" :size="16" /></span>
      <button v-if="foldable" type="button" class="ui-gt" :style="span(nameFrom, nameTo)" :aria-expanded="open" @click.stop="fold">
        {{ title }}
      </button>
      <span v-else class="ui-gt" :style="span(nameFrom, nameTo)">{{ title }}</span>
      <span v-if="midTo > nameTo" class="ui-gmid" :style="span(nameTo, midTo)" @click.stop>
        <slot name="extra" /><span class="ui-gchip"><slot name="chip" /></span>
      </span>
      <span v-if="g.col.sw" class="ui-gctl" :style="one(g.col.sw)" @click.stop><slot name="ctl" /></span>
      <span v-if="g.col.menu" class="ui-gctl" :style="one(g.col.menu)" @click.stop><slot name="menu" /></span>
      <span v-if="g.col.chev" class="ui-gctl" :style="one(g.col.chev)">
        <button
          v-if="foldable" type="button" class="fold" :class="{ on: open }" :aria-expanded="open"
          :aria-label="(open ? 'Fold ' : 'Unfold ') + title" @click.stop="fold"
        >
          <UiIcon name="chev" :size="16" />
        </button>
      </span>
    </div>
    <div v-if="open" class="rows"><slot /></div>
  </section>
</template>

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
import ButtonScope from './internal/ButtonScope.vue'
import UiIcon from './UiIcon.vue'

const p = withDefaults(defineProps<{
  title: string
  parts?: RowParts | undefined
  foldable?: boolean | undefined
  grip?: boolean | 'fixed' | undefined
  /* reorder: the group can be moved by dragging its handle or with Alt+Up and Alt+Down on its title; kind and id tell the
     page what moves, k is the focus key the title gets */
  reorder?: { kind: string; id: string; k: string } | undefined
  /* lifted: this group is the one being dragged; drop: a dragged mod would land in this (folded) group */
  lifted?: boolean | undefined
  drop?: boolean | undefined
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
/* a click on the header folds the group, except on its own controls: those do what they do, and a legacy action on
   them (a menu) still gets the click */
function head(ev: MouseEvent): void {
  if (ev.target instanceof Element && ev.target.closest('.ui-gmid, .ui-gctl')) return
  fold()
}
</script>

<template>
  <section class="sec grp ui-group" :class="{ 'shut': !open, 'ui-lifted': lifted }">
    <div class="ui-gh" :class="{ 'click': foldable, 'ui-drop': drop }" :style="{ '--rc': g.template }" @click="head">
      <span
        class="grip" :class="{ fixed: grip === 'fixed', none: !grip }" :style="one(g.col.grip)"
        :title="grip === 'fixed' ? 'Fixed position' : grip ? 'Drag to move the group' : undefined"
        :data-grip="grip === true ? reorder?.kind : undefined" :data-id="reorder?.id"
      ><UiIcon name="grip" :size="16" /></span>
      <button
        v-if="foldable" type="button" class="ui-gt" :style="span(nameFrom, nameTo)" :aria-expanded="open"
        :data-move="reorder?.kind" :data-id="reorder?.id" :data-k="reorder?.k" @click.stop="fold"
      >
        {{ title }}
      </button>
      <span v-else class="ui-gt" :style="span(nameFrom, nameTo)">{{ title }}</span>
      <span v-if="midTo > nameTo" class="ui-gmid" :style="span(nameTo, midTo)">
        <ButtonScope scope="group"><slot name="extra" /></ButtonScope><span class="ui-gchip"><ButtonScope scope="group"><slot name="chip" /></ButtonScope></span>
      </span>
      <span v-if="g.col.sw" class="ui-gctl" :style="one(g.col.sw)"><ButtonScope scope="group"><slot name="ctl" /></ButtonScope></span>
      <span v-if="g.col.menu" class="ui-gctl" :style="one(g.col.menu)"><ButtonScope scope="group"><slot name="menu" /></ButtonScope></span>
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

<style>
/* The group and its header: one grid with its rows (grid.ts). The outer container is rounded; the header and the rows
   are square, with dividers between the rows. */
.ui-group {
  background: var(--raise);
  border-radius: var(--grp-r, var(--ui-r-card));
  overflow: hidden;
  margin: 0 0 var(--ui-pad-card);
  padding: 0;

  > .rows {
    display: flex;
    flex-direction: column;
    gap: 0;
    margin: 0;
    padding: 0;

    > .mrow {
      background: var(--bg);
      border-bottom: 1px solid var(--line);

      &:last-child {
        border-bottom: 0;
      }

      /* on an app page the rows of a group are transparent over the group (the gallery shows them on the page background) */
      .mscroll & {
        background: transparent;
      }

      &:hover {
        background: var(--hover);
      }
    }

    > .empty {
      margin: var(--ui-gap-m);
      border-radius: var(--ui-r-row);
    }
  }

  > .ui-gh {
    display: grid;
    grid-template-columns: var(--rc);
    gap: var(--ui-gap-m);
    align-items: center;
    padding: 0 var(--ui-gap-m);
    min-height: var(--ui-head-h);
    background: var(--raise);

    > * {
      grid-row: 1;
      min-width: 0;
    }

    &.click {
      cursor: pointer;
      user-select: none;

      &:focus-within {
        outline: none;
      }

      &:hover .fold {
        color: var(--text);
      }
    }

    .grip {
      display: inline-flex;
      justify-content: center;
      color: var(--muted);
      opacity: 0.5;

      &.none {
        visibility: hidden;
      }
    }

    &:hover .grip {
      opacity: 1;
    }

    /* a fixed handle stays dim, also under the pointer */
    .grip.fixed {
      opacity: 0.35;
      cursor: not-allowed;
    }

    .fold {
      width: 24px;
      height: 24px;
      background: none;
      color: var(--muted);
    }
  }

  &:not(.shut) > .ui-gh {
    border-bottom: 1px solid var(--line);
  }
  /* being dragged: dim; a folded group a mod would drop into: outlined */
  &.ui-lifted {
    opacity: 0.35;
  }

  > .ui-gh.ui-drop {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
    background: var(--ui-tint);
  }

  .ui-gt {
    font-weight: 700;
    color: var(--text);
    text-align: left;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    background: none;
    padding: 0;
  }

  .ui-gmid {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 10px;

    > .pb {
      flex: 1;
      min-width: 0;
    }
  }

  .ui-gchip {
    display: inline-flex;
    flex: none;
  }

  .ui-gctl {
    display: flex;
    justify-content: center;
    align-items: center;
  }
}
</style>

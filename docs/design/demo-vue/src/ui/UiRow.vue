<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- THE list row (approved A). The grid comes from the group the row is in (UiGroup :parts), so every row of a list and its
     header line up; outside a group the row's own props make the grid. Parts left to right, each a slot or a prop:
     grip (true | 'fixed' muted | 'off' hidden), num, lead (lw), name + note + sub + extra, tags (tw), meta[] (mw[]), bar (bw), acts (aw), sw, menu,
     chev (true | 'off'). click: the row opens on a click or Enter and emits open; open shows #detail. -->
<script setup lang="ts">
import type { RowParts } from './grid'
import { computed, inject, useSlots } from 'vue'
import { provideButtonScope } from './context'
import { ROW_PARTS, rowGrid } from './grid'
import UiIcon from './UiIcon.vue'

const p = withDefaults(defineProps<{
  /* parts: this row's own grid; it wins over the group's */
  parts?: RowParts | undefined
  grip?: boolean | 'off' | 'fixed' | undefined
  num?: number | string | undefined
  lead?: boolean | undefined
  /* leadText: the lead is a muted text (a date), written from the start of its column like its header */
  leadText?: boolean | undefined
  lw?: string | undefined
  name?: string | undefined
  note?: string | undefined
  sub?: string | undefined
  tags?: boolean | undefined
  tw?: string | undefined
  meta?: string[] | undefined
  mw?: string[] | undefined
  bar?: boolean | undefined
  bw?: string | undefined
  acts?: boolean | undefined
  aw?: string | undefined
  sw?: boolean | undefined
  menu?: boolean | undefined
  chev?: boolean | 'off' | undefined
  click?: boolean | undefined
  open?: boolean | undefined
  dim?: boolean | undefined
  cls?: string | undefined
  /* mono: the name in the code font (a file name) */
  mono?: boolean | undefined
  /* reorder: the row can be moved by dragging its handle or with Alt+Up and Alt+Down on its name; kind and id tell the
     page what moves, k is the focus key the name gets */
  reorder?: { kind: string; id: string; k: string } | undefined
  /* icon: a small icon in front of the name (the engine, a bundle) */
  icon?: string | undefined
  /* tall: a higher row whose line under the name may wrap (an account, a key) */
  tall?: boolean | undefined
}>(), {
  lw: '24px',
  tw: '200px',
  meta: () => [],
  mw: () => [],
  bw: '220px',
  aw: 'max-content',
  grip: false,
  chev: false,
})
const emit = defineEmits<{ open: [] }>()
/* the buttons of a row are tonal; in an open row they sit on the open row's own fill */
provideButtonScope(() => p.open ? 'row-open' : 'row')
const slots = useSlots()
const fromGroup = inject(ROW_PARTS, null)
type Slot = 'lead' | 'tags' | 'bar' | 'acts' | 'sw' | 'menu'
const has = (n: Slot): boolean => !!p[n] || !!slots[n]
const own = computed((): RowParts => ({
  grip: !!p.grip,
  num: p.num !== undefined,
  lead: has('lead')
    ? p.lw
    : undefined,
  tags: has('tags')
    ? p.tw
    : undefined,
  meta: p.meta.map((_, i) => p.mw[i] ?? '120px'),
  bar: has('bar')
    ? p.bw
    : undefined,
  acts: has('acts')
    ? p.aw
    : undefined,
  sw: has('sw'),
  menu: has('menu'),
  chev: !!p.chev,
}))
const grid = computed(() => rowGrid(p.parts ?? fromGroup?.() ?? own.value))
function at(c: number | undefined): { gridColumn: string } | undefined {
  return c
    ? {
        gridColumn: String(c),
      }
    : undefined
}
/* a click on a button or a field in the row does that, and does not open the row */
function press(ev: MouseEvent): void {
  if (!p.click) return
  if (ev.target instanceof Element && ev.target.closest('button, a, input, select, textarea')) return
  emit('open')
}
function key(ev: KeyboardEvent): void {
  if (p.click && (ev.key === 'Enter' || ev.key === ' ') && ev.target === ev.currentTarget) {
    ev.preventDefault()
    emit('open')
  }
}
</script>

<template>
  <div class="mrow ui-row" :class="[{ open, 'ui-tall': tall }, cls]">
    <div
      class="r rc" :class="{ click }" :style="{ '--rc': grid.template }" :role="click ? 'button' : undefined"
      :tabindex="click ? 0 : undefined" :aria-expanded="click ? open : undefined" @click="press"
      @keydown="key"
    >
      <span
v-if="grid.col.grip" class="grip" :class="{ 'fixed': grip === 'fixed', 'ui-hidden': grip !== true && grip !== 'fixed' }"
        :title="reorder ? 'Drag to move. Keyboard: Alt+Up or Alt+Down.' : grip === 'fixed' ? 'Fixed position' : undefined"
        :style="at(grid.col.grip)" :data-grip="reorder?.kind" :data-id="reorder?.id"
      >
        <UiIcon name="grip" :size="16" />
      </span>
      <span v-if="grid.col.num" class="num" :style="at(grid.col.num)">{{ num }}</span>
      <span v-if="grid.col.lead" class="li" :class="{ 'ui-lt': leadText }" :style="at(grid.col.lead)"><slot name="lead" /></span>
      <div class="nmc" :style="at(grid.col.name)">
        <span
          class="nm" :class="{ dim, mono }" :tabindex="reorder ? 0 : undefined" :data-move="reorder?.kind"
          :data-id="reorder?.id" :data-k="reorder?.k"
        >
          <UiIcon v-if="icon" :name="icon" :size="18" cls="ui-nic" /><slot name="name">{{ name }}</slot><span v-if="note" class="muted ui-note"> · {{ note }}</span>
        </span>
        <div v-if="sub || $slots.sub" class="sub"><slot name="sub">{{ sub }}</slot></div>
        <slot name="extra" />
      </div>
      <span v-if="grid.col.tags" class="tg" :style="at(grid.col.tags)"><slot name="tags" /></span>
      <span v-for="(c, i) in grid.meta" :key="c" class="ver" :style="at(c)"><slot :name="`meta${i}`">{{ meta[i] }}</slot></span>
      <span v-if="grid.col.bar" class="rbar" :style="at(grid.col.bar)"><slot name="bar" /></span>
      <span v-if="grid.col.acts" class="act" :style="at(grid.col.acts)"><slot name="acts" /></span>
      <span v-if="grid.col.sw" class="swc" :style="at(grid.col.sw)"><slot name="sw" /></span>
      <span v-if="grid.col.menu" class="ui-menuc" :style="at(grid.col.menu)"><slot name="menu" /></span>
      <span v-if="grid.col.chev" class="ui-chevc" :style="at(grid.col.chev)">
        <button
          v-if="chev === true" type="button" class="chev" :class="{ on: open }" tabindex="-1"
          :aria-label="`Details for ${name || 'this row'}`" @click.stop="emit('open')"
        >
          <UiIcon name="chev" :size="16" />
        </button>
      </span>
    </div>
    <slot v-if="open" name="detail" />
  </div>
</template>

<style>
.ui-row {
  .ui-nic {
    margin-right: var(--ui-gap-m);
    vertical-align: -4px;
  }

  .ui-note {
    font-weight: 400;
  }

  /* a text lead starts where its column header starts */
  .li.ui-lt {
    justify-content: flex-start;
    color: var(--muted);
  }

  /* a row without a handle keeps its column */
  .grip.ui-hidden {
    visibility: hidden;
  }

  .nm.dim {
    color: var(--muted);
  }

  /* the menu and the chevron sit centred in their column */
  .ui-menuc,
  .ui-chevc {
    display: flex;
    justify-content: center;
    align-items: center;
  }
}

/* a tall row, and the line under the name wraps */
.ui-tall .sub {
  white-space: normal;
  line-height: 1.35;
}

/* the list rules of the legacy sheet fix the row height with !important */
/* stylelint-disable declaration-no-important -- the force layer exists to beat the legacy sheet's !important */
@layer force {
  .ui-tall .r {
    min-height: var(--ui-row-h-tall) !important;
  }
}
/* stylelint-enable declaration-no-important */
</style>

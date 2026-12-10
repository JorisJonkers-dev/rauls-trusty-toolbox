<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- THE list row (approved A). One grid; a list gives every row the same parts so the columns line up.
     Parts left to right (a slot, or a prop that turns the column on): grip, num, lead (lw), name + note + sub + extra,
     tags (tw), meta[] (mw[]), bar (bw), acts (aw), sw, menu, chev. act/arg open the row on click; open shows #detail. -->
<script setup lang="ts">
import { computed, useSlots } from 'vue'
import UiIcon from './UiIcon.vue'

const p = withDefaults(defineProps<{
  grip?: boolean | 'off' | undefined
  num?: number | string | undefined
  lead?: boolean | undefined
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
  act?: string | undefined
  arg?: string | number | undefined
  k?: string | undefined
  open?: boolean | undefined
  dim?: boolean | undefined
  cls?: string | undefined
}>(), {
  lw: '24px',
  tw: '200px',
  meta: () => [],
  mw: () => [],
  bw: '220px',
  aw: 'max-content',
  arg: '',
  grip: false,
  chev: false,
})

const slots = useSlots()
type Part = 'lead' | 'tags' | 'bar' | 'acts' | 'sw' | 'menu'
const has = (n: Part): boolean => !!p[n] || !!slots[n]
const cols = computed(() => {
  const c: string[] = []
  if (p.grip) c.push('16px')
  if (p.num !== undefined) c.push('30px')
  if (has('lead')) c.push(p.lw)
  c.push('minmax(0,1fr)')
  if (has('tags')) c.push(p.tw)
  p.meta.forEach((_, i) => c.push(p.mw[i] ?? '120px'))
  if (has('bar')) c.push(p.bw)
  if (has('acts')) c.push(p.aw)
  if (has('sw')) c.push('48px')
  if (has('menu')) c.push('32px')
  if (p.chev) c.push('28px')
  return c.join(' ')
})
</script>

<template>
  <div class="mrow" :class="[{ open }, cls]">
    <div
      class="r rc" :class="{ click: !!act }" :style="{ '--rc': cols }" :role="act ? 'button' : undefined"
      :tabindex="act ? 0 : undefined" :aria-expanded="act ? open : undefined"
      :data-act="act" :data-arg="act ? arg : undefined"
    >
      <span v-if="grip" class="grip" :style="grip === 'off' ? 'visibility:hidden' : undefined"><UiIcon name="grip" :size="16" /></span>
      <span v-if="num !== undefined" class="num">{{ num }}</span>
      <span v-if="has('lead')" class="li"><slot name="lead" /></span>
      <div class="nmc">
        <span class="nm" :style="dim ? 'color:var(--muted)' : undefined" :data-k="k">
          <slot name="name">{{ name }}</slot><span v-if="note" class="muted ui-note"> · {{ note }}</span>
        </span>
        <div v-if="sub || $slots.sub" class="sub"><slot name="sub">{{ sub }}</slot></div>
        <slot name="extra" />
      </div>
      <span class="end">
        <span v-if="has('tags')" class="tg"><slot name="tags" /></span>
        <span v-for="(m, i) in meta" :key="i" class="ver"><slot :name="`meta${i}`">{{ m }}</slot></span>
        <span v-if="has('bar')" class="rbar"><slot name="bar" /></span>
        <span v-if="has('acts')" class="act"><slot name="acts" /></span>
        <span v-if="has('sw')" class="swc"><slot name="sw" /></span>
        <slot v-if="has('menu')" name="menu"><span /></slot>
        <button
          v-if="chev === true" type="button" class="chev" :class="{ on: open }" :data-act="act" :data-arg="arg" tabindex="-1"
          :aria-label="`Details for ${name || 'this row'}`"
        >
          <UiIcon name="chev" :size="16" />
        </button>
        <span v-else-if="chev" class="chev" />
      </span>
    </div>
    <slot v-if="open" name="detail" />
  </div>
</template>

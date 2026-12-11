<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The one drop-down (approved B, hsel): looks like a value with a caret; click or Enter opens the list, ‹ › at its edges
     (on hover and focus) and Left / Right change the value without opening it. A list over 8 items gets a search field. -->
<script setup lang="ts">
import type { SelectOpt } from './types'
import { computed, nextTick, onBeforeUnmount, ref, watch } from 'vue'
import UiIcon from './UiIcon.vue'

const p = defineProps<{ opts: (string | SelectOpt)[]; label: string; dis?: boolean | undefined }>()
const value = defineModel<string>({ required: true })
const list = computed((): SelectOpt[] => p.opts.map((o) => typeof o === 'string'
  ? { t: o }
  : o))
const cur = computed(() => list.value.findIndex((o) => o.t === value.value))
const big = computed(() => list.value.length > 8)
const open = ref(false)
const q = ref('')
const root = ref<HTMLElement | null>(null)
const search = ref<HTMLInputElement | null>(null)
const shown = computed(() => list.value
  .map((o, n) => ({ ...o, n }))
  .filter((o) => !q.value || o.t.toLowerCase().includes(q.value.toLowerCase())))

function step(d: number): void {
  const n = Math.min(list.value.length - 1, Math.max(0, cur.value + d))
  const o = list.value[n]
  if (o && n !== cur.value) value.value = o.t
}
function pick(n: number): void {
  const o = list.value[n]
  if (o) value.value = o.t
  open.value = false
  root.value?.focus()
}
function toggle(): void {
  if (!p.dis) open.value = !open.value
}
function key(ev: KeyboardEvent): void {
  if (ev.target !== root.value) return
  if (ev.key === 'ArrowRight' || ev.key === 'ArrowLeft') {
    ev.preventDefault()
    step(ev.key === 'ArrowRight'
      ? 1
      : -1)
  } else if (ev.key === 'Enter' || ev.key === ' ') {
    ev.preventDefault()
    toggle()
  } else if (ev.key === 'Escape' && open.value) {
    ev.stopPropagation()
    open.value = false
  }
}
function outside(ev: PointerEvent): void {
  if (ev.target instanceof Node && !root.value?.contains(ev.target)) open.value = false
}
watch(open, (o) => {
  q.value = ''
  if (o) {
    document.addEventListener('pointerdown', outside, true)
    if (big.value) nextTick(() => search.value?.focus())
  } else {
    document.removeEventListener('pointerdown', outside, true)
  }
})
onBeforeUnmount(() => document.removeEventListener('pointerdown', outside, true))
</script>

<template>
  <span
    ref="root" class="hsel" :class="{ open }" :tabindex="dis ? undefined : 0" :role="dis ? undefined : 'combobox'"
    :aria-disabled="dis ? 'true' : undefined" aria-haspopup="listbox" :aria-expanded="open" :aria-label="label"
    @click="toggle" @keydown="key"
  >
    <button type="button" tabindex="-1" class="ar" aria-label="Previous" :disabled="cur <= 0 || dis" @click.stop="step(-1)"><UiIcon name="back" :size="14" /></button>
    <b>{{ value }}</b><span class="car"><UiIcon name="chevd" :size="14" /></span>
    <button
      type="button" tabindex="-1" class="ar" aria-label="Next" :disabled="cur >= list.length - 1 || dis"
      @click.stop="step(1)"
    ><UiIcon name="chev" :size="14" /></button>
    <ul v-if="open" class="hlist" :class="{ pop: big || list.some((o) => o.d), none: !shown.length }" role="listbox" @click.stop>
      <li v-if="big" class="hq">
        <UiIcon name="search" :size="14" />
        <input ref="search" v-model="q" type="search" :placeholder="`Search ${list.length} items`" aria-label="Search the list" @keydown.esc="open = false">
      </li>
      <template v-for="(o, i) in shown" :key="o.n">
        <li v-if="o.g && !q && o.g !== shown[i - 1]?.g" class="hg" role="presentation">{{ o.g }}</li>
        <li role="option" :aria-selected="o.n === cur" :class="{ on: o.n === cur }" @click="pick(o.n)">
          <span class="hn"><span class="ht" :title="o.t">{{ o.t }}</span><span v-if="o.d" class="hd">{{ o.d }}</span></span>
          <em v-if="o.chip" class="hchip">{{ o.chip }}</em>
          <span v-if="o.n === cur" class="hck"><UiIcon name="check" :size="14" /></span>
        </li>
      </template>
      <li class="hz" role="presentation">No match</li>
    </ul>
  </span>
</template>

<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The one drop-down (approved B, hsel): looks like a value with a caret; click or Enter opens the list, ‹ › at its edges
     (on hover and focus) and Left / Right change the value without opening it. The list is UiMenu (the one menu of the
     app): as wide as the drop-down at least, the chosen option ticked; a list over 8 items gets a search field. -->
<script setup lang="ts">
import type { MenuItem, SelectOpt } from './types'
import { computed, ref } from 'vue'
import UiIcon from './UiIcon.vue'
import UiMenu from './UiMenu.vue'

const p = defineProps<{ opts: (string | SelectOpt)[]; label: string; dis?: boolean | undefined }>()
const value = defineModel<string>({ required: true })
const list = computed((): SelectOpt[] => p.opts.map((o) => typeof o === 'string'
  ? { t: o }
  : o))
const cur = computed(() => list.value.findIndex((o) => o.t === value.value))
const items = computed((): MenuItem[] => list.value.flatMap((o, n) => [
  ...(o.g && o.g !== list.value[n - 1]?.g
    ? [
        { head: o.g },
      ]
    : []),
  {
    id: String(n),
    label: o.t,
    sub: o.d,
    chip: o.chip,
    cur: n === cur.value,
  },
]))
const open = ref(false)
const root = ref<HTMLElement | null>(null)

function step(d: number): void {
  const n = Math.min(list.value.length - 1, Math.max(0, cur.value + d))
  const o = list.value[n]
  if (o && n !== cur.value) value.value = o.t
}
function pick(it: MenuItem): void {
  const o = list.value[Number(it.id)]
  if (o) value.value = o.t
  open.value = false
  root.value?.focus()
}
function close(why: string): void {
  open.value = false
  if (why === 'escape') root.value?.focus()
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
    <UiMenu
      v-if="open" :label="label" :items="items" :anchor="root" align="left" listbox
      :search="list.length > 8 ? `Search ${list.length} items` : undefined" @pick="pick" @close="close"
    />
  </span>
</template>

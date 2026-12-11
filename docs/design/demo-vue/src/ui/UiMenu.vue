<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's menu (the ⋮ and profile menus): headings, separators and items; an item with cur is a radio item.
     A pick emits pick with the item; Up and Down move between items, Escape emits close. -->
<script setup lang="ts">
import type { MenuItem } from './types'
import { onMounted, ref } from 'vue'
import UiIcon from './UiIcon.vue'

defineProps<{ label: string; items: MenuItem[] }>()
const emit = defineEmits<{ pick: [item: MenuItem]; close: [] }>()
const root = ref<HTMLElement | null>(null)
function buttons(): HTMLElement[] {
  return [
    ...root.value?.querySelectorAll<HTMLElement>('.mi:not(:disabled)') ?? [],
  ]
}
function key(ev: KeyboardEvent): void {
  const all = buttons()
  const f = document.activeElement
  const i = f instanceof HTMLElement
    ? all.indexOf(f)
    : -1
  if (ev.key === 'ArrowDown' || ev.key === 'ArrowUp') {
    ev.preventDefault()
    const d = ev.key === 'ArrowDown'
      ? 1
      : -1
    all[(i + d + all.length) % all.length]?.focus()
  } else if (ev.key === 'Escape') {
    ev.stopPropagation()
    emit('close')
  }
}
onMounted(() => buttons()[0]?.focus())
</script>

<template>
  <div ref="root" class="menu" role="menu" :aria-label="label" @keydown="key">
    <template v-for="(it, i) in items" :key="i">
      <div v-if="it.head" class="mh">{{ it.head }}</div>
      <div v-else-if="it.sep" class="sepm" />
      <button
        v-else type="button" :role="it.cur === undefined ? 'menuitem' : 'menuitemradio'"
        :aria-checked="it.cur === undefined ? undefined : !!it.cur" class="mi" :class="{ danger: it.danger }"
        :disabled="it.dis" :title="it.title" @click="emit('pick', it)"
      >
        <UiIcon v-if="it.icon" :name="it.icon" :size="16" /><span>{{ it.label }}</span>
        <span v-if="it.note" class="muted">{{ it.note }}</span>
      </button>
    </template>
  </div>
</template>

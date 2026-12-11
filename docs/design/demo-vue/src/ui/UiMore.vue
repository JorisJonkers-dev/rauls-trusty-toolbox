<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's overflow menu (⋮): the button opens UiMenu under it, right-aligned; a pick or a click outside closes it.
     Each pick emits pick with the item, and runs the item's run() when it has one. -->
<script setup lang="ts">
import type { MenuItem } from './types'
import { onBeforeUnmount, ref, watch } from 'vue'
import UiButton from './UiButton.vue'
import UiMenu from './UiMenu.vue'

withDefaults(defineProps<{ items: MenuItem[]; title: string; icon?: string | undefined }>(), { icon: 'more' })
const emit = defineEmits<{ pick: [item: MenuItem] }>()
const open = ref(false)
const root = ref<HTMLElement | null>(null)
function pick(it: MenuItem): void {
  open.value = false
  it.run?.()
  emit('pick', it)
}
function outside(ev: PointerEvent): void {
  if (ev.target instanceof Node && !root.value?.contains(ev.target)) open.value = false
}
watch(open, (o) => o
  ? document.addEventListener('pointerdown', outside, true)
  : document.removeEventListener('pointerdown', outside, true))
onBeforeUnmount(() => document.removeEventListener('pointerdown', outside, true))
</script>

<template>
  <span ref="root" class="ui-more">
    <UiButton kind="ghost" :icon="icon" pop="menu" :exp="open" :title="title" @click="open = !open" />
    <UiMenu v-if="open" :label="title" :items="items" @pick="pick" @close="open = false" />
  </span>
</template>

<style>
/* a menu opens under its button, right-aligned */
.ui-more {
  position: relative;
  display: inline-flex;

  > .menu {
    position: absolute;
    right: 0;
    left: auto;
    top: calc(100% + 6px);
  }
}
</style>

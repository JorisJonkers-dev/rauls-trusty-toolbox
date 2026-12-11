<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's Run button with its settings (runSplit, approved A): one accent button in two halves. The left half emits
     run; the caret opens the run's settings menu (items), like UiMore. -->
<script setup lang="ts">
import type { MenuItem } from './types'
import { onBeforeUnmount, ref, watch } from 'vue'
import UiButton from './UiButton.vue'
import UiMenu from './UiMenu.vue'

withDefaults(defineProps<{
  label?: string | undefined
  icon?: string | undefined
  items: MenuItem[]
  menuTitle?: string | undefined
  dis?: boolean | undefined
  busy?: boolean | undefined
  title?: string | undefined
}>(), { label: 'Run', icon: 'play', menuTitle: 'Settings of the run' })
const emit = defineEmits<{ run: []; pick: [item: MenuItem] }>()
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
  <span ref="root" class="pacts split run ui-runsplit">
    <UiButton kind="primary" :label="label" :icon="icon" :dis="dis" :busy="busy" :title="title" @click="emit('run')" />
    <UiButton kind="primary" icon="chevd" pop="menu" :exp="open" :title="menuTitle" :dis="busy" @click="open = !open" />
    <UiMenu v-if="open" :label="menuTitle" :items="items" @pick="pick" @close="open = false" />
  </span>
</template>

<style>
/* the same menu place as UiMore: under the button, right-aligned */
.ui-runsplit {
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

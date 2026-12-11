<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The desktop window: its title bar (icon, title, minimise, maximise, close), then the app inside (#default). inline: in the page flow, at the width of its box (the gallery). -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

withDefaults(defineProps<{ title?: string | undefined; inline?: boolean | undefined }>(), { title: "Raul's Toolbox" })
const emit = defineEmits<{ close: [] }>()
</script>

<template>
  <div class="win" :class="{ 'ui-win-inline': inline }">
    <div class="tbar">
      <span class="tbi"><UiIcon name="app" :size="14" /></span><span class="tbt">{{ title }}</span><span class="tsp" />
      <span class="wbtn" aria-hidden="true">–</span><span class="wbtn" aria-hidden="true">□</span>
      <button type="button" class="wbtn close" aria-label="Close" @click="emit('close')">×</button>
    </div>
    <slot />
  </div>
</template>

<style>
/* the window drawn inside a page instead of centred on the desk */
.win.ui-win-inline {
  position: relative;
  left: auto;
  top: auto;
  transform: none;
  width: 100%;
  height: auto;
}
</style>

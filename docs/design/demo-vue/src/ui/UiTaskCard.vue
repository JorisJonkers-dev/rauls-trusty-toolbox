<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- One thing of a collection's overview as a card: its icon, a bold line with a muted line under it, and its one button
     (#default) at the end. Put several in UiTaskCards. -->
<script setup lang="ts">
import { provideButtonScope } from './context'
import UiIcon from './UiIcon.vue'

defineProps<{ icon: string; title: string; sub: string }>()

provideButtonScope('task')
</script>

<template>
  <div class="card ui-task">
    <span class="muted ui-task-i"><UiIcon :name="icon" :size="18" /></span>
    <div class="ui-task-t">
      <b>{{ title }}</b><span class="muted">{{ sub }}</span>
    </div>
    <slot />
  </div>
</template>

<style>
.ui-task {
  display: flex;
  gap: var(--ui-gap-l);
  align-items: center;
  padding: var(--ui-gap-l) var(--ui-pad-card);
}

.ui-task-i {
  display: inline-flex;
}

.ui-task-t {
  display: flex;
  flex: 1;
  flex-direction: column;
  min-width: 0;
}
</style>

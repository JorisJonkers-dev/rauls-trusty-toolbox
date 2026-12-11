<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's floating action bar. One component for every bar along the bottom: a page's actions, the unsaved-changes bar
     (note), and Setup's Back and Next. #lead sits on the left (Back), #default on the right; a note sits on the left with its icon. -->
<script setup lang="ts">
import { provideButtonScope } from './context'
import UiIcon from './UiIcon.vue'

const props = defineProps<{
  label: string
  note?: string | undefined
  noteIcon?: string | undefined
  version?: boolean | undefined
  /* above: set when another bar sits at the bottom, so this one rides above it; false puts it at the edge */
  above?: boolean | undefined
}>()

provideButtonScope('bar')
</script>

<template>
  <div class="abar" :class="{ vbar: version, above: props.above === true, below: props.above === false }" role="toolbar" :aria-label="label">
    <span v-if="note" class="note"><UiIcon :name="noteIcon ?? 'edit'" :size="16" /><span>{{ note }}</span></span>
    <template v-if="$slots.lead"><slot name="lead" /><span class="wsp" /></template>
    <slot />
  </div>
</template>

<style>
.abar {
  &.above {
    bottom: 56px;
  }

  &.below {
    bottom: 2px;
  }
}
</style>

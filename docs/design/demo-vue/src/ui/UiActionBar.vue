<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's floating action bar. One component for every bar along the bottom: a page's actions, the unsaved-changes bar
     (note), and Setup's Back and Next. #default holds the buttons; a note sits on the left with its icon. -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

defineProps<{
  label: string
  note?: string | undefined
  noteIcon?: string | undefined
  version?: boolean | undefined
}>()
</script>

<template>
  <div class="abar" :class="{ vbar: version }" role="toolbar" :aria-label="label">
    <span v-if="note" class="note"><UiIcon :name="noteIcon ?? 'edit'" :size="16" /><span>{{ note }}</span></span>
    <slot />
  </div>
</template>

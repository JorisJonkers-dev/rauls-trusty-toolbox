<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's empty and loading states of a list: one centred line, with an action after it (#default slot). -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

defineProps<{ text: string; loading?: boolean | undefined }>()
</script>

<template>
  <div class="empty" :class="{ 'ui-loading': loading }" :role="loading ? 'status' : undefined">
    <UiIcon v-if="loading" name="refresh" :size="16" cls="spin" />{{ text }} <slot />
  </div>
</template>

<style>
.ui-loading {
  display: flex;
  gap: var(--ui-gap-m);
  align-items: center;
  justify-content: center;
}
</style>

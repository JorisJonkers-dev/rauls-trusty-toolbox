<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's empty and loading states of a list: one centred line, with an action after it (#default slot) and an optional muted detail line under it. -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

defineProps<{ text: string; loading?: boolean | undefined; detail?: string | undefined }>()
</script>

<template>
  <div class="empty" :class="{ 'ui-loading': loading }" :role="loading ? 'status' : undefined">
    <UiIcon v-if="loading" name="refresh" :size="16" cls="spin" />{{ text }} <slot />
    <div v-if="detail" class="muted ui-empty-d">{{ detail }}</div>
  </div>
</template>

<style>
.empty > .ui-empty-d {
  margin-top: 6px;
}

.ui-loading {
  display: flex;
  gap: var(--ui-gap-m);
  align-items: center;
  justify-content: center;
}
</style>

<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A sentence in a dialog or a card: muted, with room under it. tight: less room, for a line that introduces a list. -->
<script setup lang="ts">
defineProps<{ text: string; tight?: boolean | undefined }>()
</script>

<template>
  <p class="ui-text" :class="{ 'ui-text-tight': tight }">{{ text }}</p>
</template>

<style>
.ui-text {
  margin: 0 0 12px;
  color: var(--muted);

  &.ui-text-tight {
    margin-bottom: 6px;
  }
}
</style>

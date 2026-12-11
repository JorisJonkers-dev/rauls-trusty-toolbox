<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- One quiet line of text between the parts of a page (what a list holds, what happens next). -->
<script setup lang="ts">
defineProps<{ text: string }>()
</script>

<template>
  <p class="ui-hint">{{ text }}</p>
</template>

<style>
.ui-hint {
  margin: 0 var(--ui-gap-s);
  color: var(--muted);
}
</style>

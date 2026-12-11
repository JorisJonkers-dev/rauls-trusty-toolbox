<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A list of rows without a group around it: the same square rows with dividers that a UiGroup holds. scroll: a list
     that stops growing at 200px (tall: 56vh) and scrolls; spaced: room above and below, for a list between two sentences; label names
     it for a screen reader. -->
<script setup lang="ts">
defineProps<{
  scroll?: boolean | undefined
  tall?: boolean | undefined
  spaced?: boolean | undefined
  label?: string | undefined
}>()
</script>

<template>
  <div class="rows" :class="{ 'ui-scroll': scroll, 'ui-tall': tall, 'ui-spaced': spaced }" :role="label ? 'list' : undefined" :aria-label="label"><slot /></div>
</template>

<style>
.rows.ui-scroll {
  max-height: 200px;
  overflow: auto;
}

.rows.ui-scroll.ui-tall {
  max-height: 56vh;
}

.rows.ui-spaced {
  margin: 10px 0;
}
</style>

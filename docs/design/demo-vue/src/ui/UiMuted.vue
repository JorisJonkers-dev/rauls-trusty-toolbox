<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A word or a line in the muted colour. tag: the element it is drawn as (a span, or a p for a line of its own). -->
<script setup lang="ts">
withDefaults(defineProps<{ tag?: 'span' | 'p' | 'div' | undefined }>(), { tag: 'span' })
</script>

<template>
  <component :is="tag" class="ui-muted"><slot /></component>
</template>

<style>
.ui-muted {
  color: var(--muted);
}
</style>

<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The detail under an open row (#detail of UiRow): an optional muted title, label and value pairs, then the row's actions (#acts). -->
<script setup lang="ts">
import type { KvItem } from './UiKv.vue'
import UiKv from './UiKv.vue'

defineProps<{ items: KvItem[]; title?: string | undefined }>()
</script>

<template>
  <div class="mdet">
    <div v-if="title" class="muted ui-det-t">{{ title }}</div>
    <UiKv :items="items" narrow />
    <div v-if="$slots.acts" class="acts"><slot name="acts" /></div>
  </div>
</template>

<style>
.mdet > .ui-det-t {
  grid-column: 1 / -1;
  margin: 4px 0;
}
</style>

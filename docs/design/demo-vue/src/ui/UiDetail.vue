<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The detail under an open row (#detail of UiRow): label and value pairs, then the row's actions (#acts). -->
<script setup lang="ts">
import UiKv from './UiKv.vue'

defineProps<{ items: [label: string, value: string][] }>()
</script>

<template>
  <div class="mdet">
    <UiKv :items="items" />
    <div v-if="$slots.acts" class="acts"><slot name="acts" /></div>
  </div>
</template>

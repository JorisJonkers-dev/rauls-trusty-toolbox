<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A short choice between two or three values, drawn as underlined options. -->
<script setup lang="ts">
defineProps<{ opts: [string, string][]; value: string; act: string; label: string }>()
</script>

<template>
  <span class="segc ui-seg" role="group" :aria-label="label">
    <button
      v-for="[v, t] in opts" :key="v" type="button" :aria-pressed="v === value" :data-act="act" :data-arg="v"
      :data-k="`${act}:${v}`"
    >
      {{ t }}
    </button>
  </span>
</template>

<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's stat tiles: [label, value, tone] where tone is okc | warnc | errc | ''. -->
<script setup lang="ts">
defineProps<{ tiles: [string, string | number, string?][] }>()
</script>

<template>
  <div class="stiles">
    <div v-for="[label, value, tone] in tiles" :key="label" class="stile">
      <div class="sl">{{ label }}</div><div class="sv" :class="tone">{{ value }}</div>
    </div>
  </div>
</template>

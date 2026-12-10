<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A folder path in a row: monospace, cut in the middle when long, the full path on hover. Empty: the none text, muted. -->
<script setup lang="ts">
withDefaults(defineProps<{ path?: string; none?: string }>(), { path: '', none: 'Not set' })
</script>

<template>
  <span v-if="path" class="mono ui-path" :title="path">{{ path }}</span><span v-else class="muted">{{ none }}</span>
</template>

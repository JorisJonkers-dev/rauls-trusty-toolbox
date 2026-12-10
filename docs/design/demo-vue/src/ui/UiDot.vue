<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's attention dot: amber for a warning, red for a problem; the title says why. -->
<script setup lang="ts">
defineProps<{ sev: 'warn' | 'err'; why: string }>()
</script>

<template>
<span class="ndot" :class="sev" role="img" :title="why" :aria-label="why" />
</template>

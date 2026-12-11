<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Where a mod comes from, as muted text; mark puts the site's first letter in a small square in front of it (a mod on a
     site of its own, not Nexus Mods). -->
<script setup lang="ts">
defineProps<{ name: string; mark?: boolean | undefined; title?: string | undefined }>()
</script>

<template>
  <span class="muted" :title="title ?? name"><span v-if="mark && name" class="smark" aria-hidden="true">{{ name.trim().charAt(0).toUpperCase() }}</span>{{ name }}</span>
</template>

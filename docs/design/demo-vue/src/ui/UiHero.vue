<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Setup's welcome card: the mark (#mark) over the title, the lead and a muted line, then its one big button (#action), all centred. -->
<script setup lang="ts">
defineProps<{ title: string; lead: string; note?: string | undefined }>()
</script>

<template>
  <div class="hero welcome">
    <slot name="mark" />
    <div><h1>{{ title }}</h1><p class="lead">{{ lead }}</p><p v-if="note" class="muted" style="margin:0">{{ note }}</p></div>
    <div v-if="$slots.action" class="hero-act"><slot name="action" /></div>
  </div>
</template>

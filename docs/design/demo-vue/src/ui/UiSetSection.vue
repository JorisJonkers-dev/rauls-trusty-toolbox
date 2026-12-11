<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- One section of settings: its heading, then its rows (UiSetRow). UiSetGap splits it into groups without a second
     heading. id: the anchor the search and the sidebar jump to. -->
<script setup lang="ts">
defineProps<{ title: string; id?: string | undefined }>()
</script>

<template>
  <section :id="id" class="gsec"><h3 class="gsh">{{ title }}</h3><slot /></section>
</template>

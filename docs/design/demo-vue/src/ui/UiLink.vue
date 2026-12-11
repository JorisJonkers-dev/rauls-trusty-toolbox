<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The one text link (the Details link of a notice): a button that looks like a link; the page handles @click. -->
<script setup lang="ts">
defineProps<{ label: string }>()
</script>

<template>
  <button type="button" class="lnk">{{ label }}</button>
</template>

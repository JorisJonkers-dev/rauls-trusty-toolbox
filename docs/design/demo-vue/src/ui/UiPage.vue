<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A page: its bar, then its body. Pages only put components inside; they carry no markup or styling of their own. -->
<script setup lang="ts">
defineProps<{ id: string }>()
</script>

<template>
  <div class="pg ui-page" :data-key="id"><slot name="bar" /><div class="ui-body"><slot /></div></div>
</template>

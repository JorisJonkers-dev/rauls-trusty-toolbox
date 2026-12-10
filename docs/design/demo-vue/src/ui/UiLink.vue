<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's text link (the Details link of a notice): runs an action. -->
<script setup lang="ts">
withDefaults(defineProps<{ label: string; act: string; arg?: string | undefined }>(), { arg: '' })
</script>

<template>
  <button type="button" class="lnk" :data-act="act" :data-arg="arg" :data-k="`${act}:${arg}`">{{ label }}</button>
</template>

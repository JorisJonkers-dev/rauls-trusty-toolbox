<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A link inside running text that runs an action. -->
<script setup lang="ts">
withDefaults(defineProps<{ label: string; act: string; arg?: string }>(), { arg: '' })
</script>

<template>
  <button type="button" class="ui-link" :data-act="act" :data-arg="arg" :data-k="`${act}:${arg}`">{{ label }}</button>
</template>

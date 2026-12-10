<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The one switch. on: true | false | 'mixed'. -->
<script setup lang="ts">
withDefaults(defineProps<{ on?: boolean | 'mixed' | undefined; act: string; arg?: string | number | undefined; label: string; dis?: boolean | undefined }>(), { on: false, arg: '' })
</script>

<template>
  <button
    type="button" class="sw" role="switch" :aria-checked="on === 'mixed' ? 'mixed' : !!on" :data-act="act"
    :data-arg="arg" :data-k="`${act}:${arg}`" :aria-label="label" :title="label" :disabled="dis"
  />
</template>

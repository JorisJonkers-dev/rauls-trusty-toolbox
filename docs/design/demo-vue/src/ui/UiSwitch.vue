<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The one switch. v-model: true | false | 'mixed'; a click on mixed turns it on. -->
<script setup lang="ts">
defineProps<{ label: string; dis?: boolean | undefined }>()
const on = defineModel<boolean | 'mixed' | undefined>({ default: false })
</script>

<template>
  <button
    type="button" class="sw" role="switch" :aria-checked="on === 'mixed' ? 'mixed' : on" :aria-label="label"
    :title="label" :disabled="dis" @click="on = on !== true"
  />
</template>

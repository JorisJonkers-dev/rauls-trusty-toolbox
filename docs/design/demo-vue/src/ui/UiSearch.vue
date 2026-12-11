<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's search field (compact: icon and placeholder, no visible label). v-model holds the text; k is the focus
     key a page can ask to focus after it renders (data-k). -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

withDefaults(defineProps<{ label: string; ph?: string | undefined; k?: string | undefined }>(), { ph: 'Search' })
const q = defineModel<string | undefined>({ default: '' })
</script>

<template>
  <label class="srch">
    <UiIcon name="search" :size="16" /><span class="sr-only">{{ label }}</span>
    <input v-model="q" type="search" :placeholder="ph" :data-k="k">
  </label>
</template>

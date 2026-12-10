<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's search field (compact: icon and placeholder, no visible label). -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

withDefaults(defineProps<{ label: string; ph?: string | undefined; value?: string | undefined; input: string; k: string; fb?: string | undefined }>(), { ph: 'Search', value: '' })
</script>

<template>
  <label class="srch">
    <UiIcon name="search" :size="16" /><span class="sr-only">{{ label }}</span>
    <input type="search" :placeholder="ph" :value="value" :data-val="value" :data-in="input" :data-k="k" :data-fb="fb">
  </label>
</template>

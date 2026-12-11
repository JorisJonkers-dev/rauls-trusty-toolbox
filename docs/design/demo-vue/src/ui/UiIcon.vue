<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The one icon: 24 px grid, 1.6 px stroke, round caps, in the current text colour. name is a key of icons.ts. -->
<script setup lang="ts">
import { computed } from 'vue'
import { ICONS } from './icons'

const p = withDefaults(defineProps<{ name: string; size?: number | undefined; cls?: string | undefined }>(), { size: 18, cls: '' })
const inner = computed(() => ICONS[p.name] ?? '')
</script>

<template>
  <svg
    class="i" :class="cls" :width="size" :height="size" viewBox="0 0 24 24" fill="none" stroke="currentColor"
    stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" v-html="inner"
  />
</template>

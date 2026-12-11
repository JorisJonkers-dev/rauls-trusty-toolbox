<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Setup's step heading: one question per step, its icon, and at most one line under it. -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

defineProps<{ icon: string; q: string; sub?: string | undefined }>()
</script>

<template>
  <div class="wq">
    <span class="wqi"><UiIcon :name="icon" :size="22" /></span>
    <div><h2>{{ q }}</h2><p v-if="sub" class="muted">{{ sub }}</p></div>
  </div>
</template>

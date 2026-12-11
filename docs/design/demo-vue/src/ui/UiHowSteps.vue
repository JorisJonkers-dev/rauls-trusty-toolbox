<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- How it works: a few numbered steps side by side, each a small card with its icon and one line. -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

defineProps<{ steps: [icon: string, text: string][] }>()
</script>

<template>
  <div class="mdwhow">
    <div v-for="([icon, text], i) in steps" :key="text" class="card mdwstepc">
      <span class="wqi"><UiIcon :name="icon" /></span><b>{{ i + 1 }}. {{ text }}</b>
    </div>
  </div>
</template>

<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- How it works: a few numbered steps side by side, each a small card with its icon and one line. -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

defineProps<{ steps: [icon: string, text: string][] }>()
</script>

<template>
  <div class="ui-how">
    <div v-for="([icon, text], i) in steps" :key="text" class="ui-how-s">
      <span class="ui-how-i"><UiIcon :name="icon" /></span><b>{{ i + 1 }}. {{ text }}</b>
    </div>
  </div>
</template>

<style>
.ui-how {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 10px;
  margin: 0 0 var(--ui-gap-m);
}

.ui-how-s {
  display: flex;
  align-items: center;
  gap: 10px;
  margin: 0;
  padding: var(--ui-gap-l);
  border-radius: var(--ui-r-card);
  background: var(--raise2);

  [data-hc="1"] & {
    border: 1px solid var(--line);
  }
}

.ui-how-i {
  display: inline-flex;
  flex: none;
  align-items: center;
  justify-content: center;
  width: 40px;
  height: 40px;
  border-radius: var(--ui-r-tile);
  background: var(--raise2);
  color: var(--accent);
}
</style>

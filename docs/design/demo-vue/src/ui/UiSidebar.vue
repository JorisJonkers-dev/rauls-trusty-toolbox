<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's sidebar: headed groups of pages; the current page is marked, a running job shows a spinner, and attention
     shows as the shared dot. -->
<script setup lang="ts">
import type { NavGroup } from './types'
import UiDot from './UiDot.vue'
import UiIcon from './UiIcon.vue'

defineProps<{ groups: NavGroup[]; cur: string }>()
</script>

<template>
  <nav class="side" aria-label="Pages">
    <template v-for="g in groups" :key="g.head">
      <div class="navh">{{ g.head }}</div>
      <button
        v-for="it in g.items" :key="it.id" type="button" class="nav" :class="{ on: it.on ?? it.id === cur }"
        data-act="nav" :data-arg="it.id" :data-k="`nav:${it.id}`" :aria-current="it.id === cur ? 'page' : undefined"
      >
        <UiIcon :name="it.icon" /><span>{{ it.label }}</span>
        <span v-if="it.busy" class="jspin" role="img" :aria-label="`${it.label}: running`" title="Running">
          <UiIcon name="refresh" :size="16" cls="spin" />
        </span>
        <UiDot v-if="it.dot" :sev="it.dot.sev" :why="it.dot.why" />
      </button>
    </template>
  </nav>
</template>

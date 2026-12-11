<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's menu (the ⋮ and profile menus): headings, separators and items; an item with cur is a radio item. -->
<script setup lang="ts">
import type { MenuItem } from './types'
import UiIcon from './UiIcon.vue'

defineProps<{ label: string; items: MenuItem[] }>()
</script>

<template>
  <div class="menu" role="menu" :aria-label="label">
    <template v-for="(it, i) in items" :key="i">
      <div v-if="it.head" class="mh">{{ it.head }}</div>
      <div v-else-if="it.sep" class="sepm" />
      <button
        v-else type="button" :role="it.cur === undefined ? 'menuitem' : 'menuitemradio'"
        :aria-checked="it.cur === undefined ? undefined : !!it.cur" class="mi" :class="{ danger: it.danger }"
        :data-act="it.act" :data-arg="it.arg ?? ''" :disabled="it.dis" :title="it.title"
      >
        <UiIcon v-if="it.icon" :name="it.icon" :size="16" /><span>{{ it.label }}</span>
        <span v-if="it.note" class="muted">{{ it.note }}</span>
      </button>
    </template>
  </div>
</template>

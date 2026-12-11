<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's empty and loading states of a list: one centred line, with an action after it (#default slot) and an optional muted detail line under it. -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

defineProps<{
  text: string
  loading?: boolean | undefined
  detail?: string | undefined
  /* drop: an empty group is itself the slot a dragged mod lands in; over: the mod is above it */
  drop?: boolean | undefined
  over?: boolean | undefined
}>()
</script>

<template>
  <div class="empty" :class="{ 'ui-loading': loading, 'ui-dslot': drop, 'ui-over': over }" :role="loading ? 'status' : undefined">
    <UiIcon v-if="loading" name="refresh" :size="16" cls="spin" />{{ text }} <slot />
    <div v-if="detail" class="muted ui-empty-d">{{ detail }}</div>
  </div>
</template>

<style>
.empty > .ui-empty-d {
  margin-top: 6px;
}

.empty.ui-dslot {
  display: flex;
  align-items: center;
  justify-content: center;
  min-height: 45px;
  padding: 0;
  border: 1px dashed var(--line);
  border-radius: var(--ui-r-row);

  &.ui-over {
    border: 2px solid var(--accent);
    background: var(--ui-tint);
    color: var(--text);
    font-weight: 600;
  }
}

.ui-loading {
  display: flex;
  gap: var(--ui-gap-m);
  align-items: center;
  justify-content: center;
}
</style>

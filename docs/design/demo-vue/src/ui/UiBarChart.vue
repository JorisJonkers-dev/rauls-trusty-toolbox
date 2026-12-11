<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A bar chart of one value per item: the bars are as high as their value against the highest. A bar with a tone is
     drawn in that tone and carries a mark above it; the selected bar is outlined. Hovering a bar shows its tip; a click
     emits pick with the item's id (a second click on the picked bar is the page's to read). -->
<script setup lang="ts">
export interface BarItem {
  id: string
  value: number
  /* label: what a screen reader says for the bar */
  label: string
  tip: string
  /* tone: warn marks the bar */
  tone?: 'warn' | undefined
  selected?: boolean | undefined
}
const p = defineProps<{ items: BarItem[]; label: string }>()
const emit = defineEmits<{ pick: [id: string] }>()
function height(v: number): string {
  const top = Math.max(1, ...p.items.map((i) => i.value))
  return `${Math.max(2, Math.round(v / top * 100))}%`
}
</script>

<template>
  <div class="ui-bchart" role="list" :aria-label="label">
    <button
      v-for="i in items" :key="i.id" type="button" role="listitem" class="ui-bbar"
      :class="[i.tone ? `ui-bbar-${i.tone}` : '', { 'ui-bbar-sel': i.selected }]" :style="{ height: height(i.value) }"
      :aria-pressed="!!i.selected" :data-tip="i.tip" :aria-label="i.label" @click="emit('pick', i.id)"
    />
  </div>
</template>

<style>
.ui-bchart {
  display: flex;
  align-items: flex-end;
  gap: 3px;
  height: 96px;
  padding-top: 14px;
}

.ui-bbar {
  flex: 1;
  min-width: 3px;
  position: relative;
  padding: 0;
  background: var(--accent);
  opacity: 0.7;
  border-radius: var(--ui-r-row) var(--ui-r-row) 0 0;

  &.ui-bbar-warn {
    background: var(--warn);
    opacity: 0.9;

    /* the mark over a bar that needs a look */
    &::after {
      content: '';
      position: absolute;
      top: -10px;
      left: 50%;
      width: 6px;
      height: 6px;
      margin-left: -3px;
      border-radius: 50%;
      background: var(--warn);
    }
  }

  &:hover,
  &:focus-visible {
    opacity: 1;
  }

  &.ui-bbar-sel {
    opacity: 1;
    outline: 2px solid var(--text);
    outline-offset: 1px;
  }
}
</style>

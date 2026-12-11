<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The tab bar (utabs): tabs with an optional count and the shared attention dot, then the tab's action on the right
     (#action, a button and a ⋮ at most). v-model is the current tab id. -->
<script setup lang="ts">
import { providePlace, useArea } from './context'
import UiChip from './UiChip.vue'
import UiDot from './UiDot.vue'

defineProps<{ tabs: Tab[] }>()

providePlace('tabs')
const onPage = useArea() === 'page'

export interface Tab { id: string; label: string; n?: number | undefined; dot?: { sev: 'warn' | 'err'; why: string } | undefined }
const cur = defineModel<string>({ required: true })
</script>

<template>
  <div class="ui-tabs" :class="{ 'ui-tabs-page': onPage }" role="tablist">
    <button v-for="t in tabs" :key="t.id" type="button" role="tab" class="ui-tab" :aria-selected="t.id === cur" @click="cur = t.id">
      {{ t.label }}<UiChip v-if="t.n" :n="t.n" /><UiDot v-if="t.dot" :sev="t.dot.sev" :why="t.dot.why" tab />
    </button>
    <span v-if="$slots.action" class="ui-tabs-act"><slot name="action" /></span>
  </div>
</template>

<style>
.ui-tabs {
  display: flex;
  flex: none;
  align-items: stretch;
  gap: 2px;
  background: var(--bg);
  box-shadow: inset 0 -1px 0 var(--line);

  /* on an app page the row sticks under the page bar and runs to the edges of the page */
  &.ui-tabs-page {
    position: sticky;
    top: calc(52px - var(--pad));
    z-index: 6;
    margin: 0 calc(-1 * var(--gut, var(--pad)));
    padding: 0 var(--gut, var(--pad));
  }
}

.ui-tab {
  display: inline-flex;
  align-items: center;
  gap: var(--btn-ig);
  height: var(--h);
  padding: 0 var(--ui-gap-l);
  border-bottom: 2px solid transparent;
  border-radius: 0;
  background: none;
  color: var(--muted);

  &:hover {
    color: var(--text);
  }

  &[aria-selected="true"] {
    border-bottom-color: var(--accent);
    color: var(--text);
  }
}

/* the tab's action, at the right end */
.ui-tabs-act {
  display: flex;
  align-self: stretch;
  align-items: center;
  gap: var(--ui-gap-m);
  margin: 0 0 0 auto;
}
</style>

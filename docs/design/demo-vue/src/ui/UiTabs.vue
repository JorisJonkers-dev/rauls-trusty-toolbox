<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The tab bar (utabs): tabs with an optional count and the shared attention dot, then the tab's action on the right
     (#action, a button and a ⋮ at most). v-model is the current tab id. -->
<script setup lang="ts">
import { providePlace } from './context'
import UiChip from './UiChip.vue'
import UiDot from './UiDot.vue'

defineProps<{ tabs: Tab[] }>()

providePlace('tabs')

export interface Tab { id: string; label: string; n?: number | undefined; dot?: { sev: 'warn' | 'err'; why: string } | undefined }
const cur = defineModel<string>({ required: true })
</script>

<template>
  <div class="utabs" role="tablist">
    <button v-for="t in tabs" :key="t.id" type="button" role="tab" :aria-selected="t.id === cur" @click="cur = t.id">
      {{ t.label }}<UiChip v-if="t.n" :n="t.n" /><UiDot v-if="t.dot" :sev="t.dot.sev" :why="t.dot.why" tab />
    </button>
    <span v-if="$slots.action" class="tabact"><slot name="action" /></span>
  </div>
</template>

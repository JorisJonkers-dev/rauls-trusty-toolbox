<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's job card (approved, "terrific"): kind icon, title, state and one action; the bar under it at full width;
     then the card's own lines (#default). The bar is the time bar of the job. -->
<script setup lang="ts">
import type { TimeBar } from './types'
import { computed } from 'vue'
import { provideButtonScope } from './context'
import UiIcon from './UiIcon.vue'
import UiStatus from './UiStatus.vue'
import UiTimeBar from './UiTimeBar.vue'

const p = withDefaults(defineProps<{
  kind?: string | undefined
  title: string
  state?: 'idle' | 'running' | 'paused' | 'failed' | 'done' | undefined
  stateText?: string | undefined
  bar: TimeBar
  /* note: a muted line under the bar */
  note?: string | undefined
}>(), { kind: 'box', state: 'running' })

provideButtonScope('sunk')

const ST = {
  idle: ['wait', 'Waiting'],
  running: ['run', 'Running'],
  paused: ['off', 'Paused'],
  failed: ['err', 'Failed'],
  done: ['ok', 'Done'],
}
const st = computed(() => ST[p.state])
</script>

<template>
  <div class="card sunk jcard" :class="`st-${state}`" role="status" :aria-label="`${title}: ${st[1]}`">
    <div class="jh">
      <span class="jk"><UiIcon :name="kind" /></span><b class="jt" :title="title">{{ title }}</b>
      <UiStatus :kind="st[0]" :label="stateText || st[1]" />
      <span v-if="$slots.action" class="ja"><slot name="action" /></span>
    </div>
    <UiTimeBar v-bind="bar" />
    <div v-if="note" class="muted ui-jnote">{{ note }}</div>
    <slot />
  </div>
</template>

<style>
.jcard > .ui-jnote {
  margin-top: 6px;
}
</style>

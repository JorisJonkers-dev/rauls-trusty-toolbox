<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A download run in one job card: the bar of the run, then every mod in it. Automatic ones download by themselves; the
     one that needs the person now has Open page, Choose file and Skip in its row, and the list scrolls to it. Each mod
     coming in shows Downloading with a moving arrow (with its share when Raul downloads it); wrong version says what to do. Emits open, choose and skip with the mod's id, and stop. -->
<script setup lang="ts">
import type { RowParts } from './grid'
import { nextTick, ref, watch } from 'vue'
import UiBar from './UiBar.vue'
import UiButton from './UiButton.vue'
import UiJobCard from './UiJobCard.vue'
import UiRow from './UiRow.vue'
import UiRows from './UiRows.vue'
import UiStatus from './UiStatus.vue'

export interface RunItem {
  id: string
  name: string
  meta: string
  st: 'done' | 'running' | 'queued' | 'paused' | 'now' | 'needs' | 'waiting' | 'wrong' | 'skipped'
  p: number | null
  /* downloaded by Raul (Nexus Premium), not by the person */
  auto?: boolean | undefined
}
const p = defineProps<{
  title: string
  all: boolean
  skipped: number
  done: number
  total: number
  right: string
  items: RunItem[]
}>()
const emit = defineEmits<{ open: [id: string]; choose: [id: string]; skip: [id: string]; stop: [] }>()
const PARTS: RowParts = {
  meta: ['130px'],
  acts: '270px',
}
const box = ref<HTMLElement | null>(null)
/* the row that needs the person scrolls into view */
watch(() => p.items.findIndex((x) => x.st === 'now' || x.st === 'running'), (i) => {
  nextTick(() => box.value?.querySelectorAll('.mrow')[i]?.scrollIntoView({ block: 'nearest' }))
}, { immediate: true })
</script>

<template>
  <UiJobCard
    kind="dl" :title="title" :state="all ? 'done' : 'running'" :state-text="all ? (skipped ? `${skipped} skipped` : 'Done') : undefined"
    :bar="{ segs: [['ok', done]], total: Math.max(1, total), left: `${done} of ${total} downloaded`, centre: `${Math.round(100 * done / Math.max(1, total))} %`, right }"
  >
    <template #action><UiButton kind="ghost" sm :label="all ? 'Close' : 'Stop'" @click="emit('stop')" /></template>
    <div ref="box" class="ui-run-list" tabindex="0" aria-label="Mods of this run">
      <UiRows>
        <UiRow v-for="x in items" :key="x.id" :parts="PARTS" :name="x.name" :meta="[x.meta]" :cls="x.st === 'now' ? 'jnow' : undefined">
          <template #acts>
            <UiStatus v-if="x.st === 'done'" kind="ok" label="Downloaded" />
            <span v-else-if="x.st === 'running'" class="ui-run-dl">
              <UiBar :p="x.p ?? 0" /><UiStatus kind="dling" :label="`Downloading ${Math.round(100 * (x.p ?? 0))} %`" />
            </span>
            <UiStatus v-else-if="x.st === 'queued' || x.st === 'paused'" kind="wait" :label="x.st === 'paused' ? 'Paused' : 'Queued'" />
            <UiStatus v-else-if="x.st === 'skipped'" kind="off" label="Skipped" />
            <template v-else-if="x.st === 'waiting'">
              <span class="ui-run-dl"><UiBar tone="ind" /><UiStatus kind="dling" label="In your browser" /></span><UiButton kind="ghost" sm icon="folder" title="Choose the file" @click="emit('choose', x.id)" />
            </template>
            <template v-else-if="x.st === 'wrong'">
              <UiStatus kind="warn" label="Wrong version" /><UiButton kind="sec" sm icon="ext" label="Open page" @click="emit('open', x.id)" />
            </template>
            <template v-else-if="x.st === 'now'">
              <UiButton kind="primary" sm icon="ext" label="Open page" @click="emit('open', x.id)" />
              <UiButton kind="ghost" sm icon="folder" title="Choose the file" @click="emit('choose', x.id)" />
              <UiButton kind="ghost" sm label="Skip" @click="emit('skip', x.id)" />
            </template>
            <UiStatus v-else kind="wait" label="Needs you" />
          </template>
        </UiRow>
      </UiRows>
    </div>
  </UiJobCard>
</template>

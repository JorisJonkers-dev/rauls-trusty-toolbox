<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A download run: the bar of the run, then one boxed row per mod. It has no box of its own: it sits in a card. Every
     row ends in the same three columns, so automatic and manual runs line up: a small bar (only while the mod comes in),
     the state in a fixed width, then the row's buttons. Automatic mods go Queued, Downloading, Downloaded by themselves.
     The mod that needs the person has Open page, Choose file and Skip; once its page is open it shows In your browser
     until the file is picked up. Emits open, choose and skip with the mod's id. -->
<script setup lang="ts">
import type { RowParts } from './grid'
import { computed, nextTick, ref, watch } from 'vue'
import UiBar from './UiBar.vue'
import UiButton from './UiButton.vue'
import UiRow from './UiRow.vue'
import UiRows from './UiRows.vue'
import UiStatus from './UiStatus.vue'
import UiTimeBar from './UiTimeBar.vue'

export interface RunItem {
  id: string
  name: string
  meta: string
  st: 'done' | 'running' | 'queued' | 'paused' | 'now' | 'needs' | 'waiting' | 'wrong' | 'skipped'
  p: number | null
  /* downloaded by Raul (Nexus Premium), not by the person */
  auto?: boolean | undefined
}
const p = defineProps<{ items: RunItem[]; note?: string | undefined }>()
const emit = defineEmits<{ open: [id: string]; choose: [id: string]; skip: [id: string] }>()
const done = computed(() => p.items.filter((x) => x.st === 'done' || x.st === 'skipped').length)
const PARTS: RowParts = { acts: '388px' }
const box = ref<HTMLElement | null>(null)
/* the row that needs the person scrolls into view */
watch(() => p.items.findIndex((x) => x.st === 'now' || x.st === 'running'), (i) => {
  nextTick(() => box.value?.querySelectorAll('.mrow')[i]?.scrollIntoView({ block: 'nearest' }))
}, { immediate: true })
</script>

<template>
  <div class="ui-run">
    <UiTimeBar
      :segs="[['ok', done]]" :total="Math.max(1, items.length)" :left="`${done} of ${items.length} downloaded`"
      :centre="`${Math.round(100 * done / Math.max(1, items.length))} %`" :right="note"
    />
    <div ref="box" class="ui-run-list" tabindex="0" aria-label="Mods of this run">
      <UiRows>
        <UiRow v-for="x in items" :key="x.id" :parts="PARTS" :name="x.name" :sub="x.meta" :cls="x.st === 'now' ? 'jnow' : undefined">
          <template #acts>
            <span class="ui-run-cols">
              <span class="ui-run-b">
                <UiBar v-if="x.st === 'running'" :p="x.p ?? 0" />
                <UiBar v-else-if="x.st === 'waiting'" tone="ind" />
              </span>
              <span class="ui-run-s">
                <UiStatus v-if="x.st === 'done'" kind="ok" label="Downloaded" />
                <UiStatus v-else-if="x.st === 'running'" kind="dling" :label="`Downloading ${Math.round(100 * (x.p ?? 0))} %`" />
                <UiStatus v-else-if="x.st === 'waiting'" kind="dling" label="In your browser" />
                <UiStatus v-else-if="x.st === 'paused'" kind="wait" label="Paused" />
                <UiStatus v-else-if="x.st === 'skipped'" kind="off" label="Skipped" />
                <UiStatus v-else-if="x.st === 'wrong'" kind="warn" label="Wrong version" />
                <UiStatus v-else-if="x.st === 'now'" kind="hand" label="Needs you" />
                <UiStatus v-else kind="wait" label="Queued" />
              </span>
              <span class="ui-run-a">
                <UiButton v-if="x.st === 'waiting'" kind="ghost" sm icon="folder" label="Choose file" @click="emit('choose', x.id)" />
                <UiButton v-else-if="x.st === 'wrong'" kind="sec" sm icon="ext" label="Open page" @click="emit('open', x.id)" />
                <template v-else-if="x.st === 'now'">
                  <UiButton kind="primary" sm icon="ext" label="Open page" @click="emit('open', x.id)" />
                  <UiButton kind="ghost" sm icon="folder" title="Choose the file yourself" @click="emit('choose', x.id)" />
                  <UiButton kind="ghost" sm label="Skip" @click="emit('skip', x.id)" />
                </template>
              </span>
            </span>
          </template>
        </UiRow>
      </UiRows>
    </div>
  </div>
</template>

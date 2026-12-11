<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Gallery: every control at rest, hovered, focused and disabled, side by side. The hover and focus styles are the
     real ones, copied by forceStates onto the .jg-h and .jg-f wrappers. -->
<script setup lang="ts">
import type { PickItem } from '../ui'
import { nextTick, onMounted, ref } from 'vue'
import { UiButton, UiCheckbox, UiField, UiPickList, UiRow, UiRows, UiSearch, UiSelect, UiSwitch } from '../ui'
import { forceStates, markStates } from './forceStates'
import PageStage from './PageStage.vue'

const box = ref<HTMLElement | null>(null)
onMounted(() => {
  forceStates()
  nextTick(() => box.value && markStates(box.value))
})
const COLS = [
  ['Rest', ''],
  ['Hover', 'jg-h'],
  ['Focus', 'jg-f'],
] as const
const on = ref(true)
const tick = ref(true)
const q = ref('')
const sel = ref('Ultra')
const pick = ref<string | null>(null)
const item: PickItem[] = [
  {
    id: 'a',
    icon: 'drive',
    title: 'Game drive',
    sub: 'D:\\RaulsToolbox',
    path: true,
    meta: '142 GB free',
  },
]
</script>

<template>
  <section ref="box" class="jg-item">
    <h2>Hover and focus</h2>
    <PageStage>
      <div class="pg jg-states">
        <span />
        <b v-for="[c] in COLS" :key="c">{{ c }}</b><b>Disabled</b>
        <template v-for="k in (['primary', 'sec', 'ghost'] as const)" :key="k">
          <span class="muted">Button, {{ k }}</span>
          <div v-for="[c, cls] in COLS" :key="c" :class="cls"><UiButton :kind="k" label="Install" icon="dl" /></div>
          <div><UiButton :kind="k" label="Install" icon="dl" dis /></div>
        </template>
        <span class="muted">Button, danger</span>
        <div v-for="[c, cls] in COLS" :key="c" :class="cls"><UiButton kind="sec" danger label="Delete" icon="trash" /></div>
        <div><UiButton kind="sec" danger label="Delete" icon="trash" dis /></div>
        <span class="muted">Icon button</span>
        <div v-for="[c, cls] in COLS" :key="c" :class="cls"><UiButton kind="ghost" icon="more" title="More" /></div>
        <div><UiButton kind="ghost" icon="more" title="More" dis /></div>
        <span class="muted">Switch</span>
        <div v-for="[c, cls] in COLS" :key="c" :class="cls"><UiSwitch v-model="on" label="Switch" /></div>
        <div><UiSwitch v-model="on" label="Switch" dis /></div>
        <span class="muted">Checkbox</span>
        <div v-for="[c, cls] in COLS" :key="c" :class="cls"><UiCheckbox v-model="tick" label="Checkbox" /></div>
        <div><UiCheckbox v-model="tick" label="Checkbox" dis /></div>
        <span class="muted">Select</span>
        <div v-for="[c, cls] in COLS" :key="c" :class="cls"><UiSelect v-model="sel" :opts="['Low', 'High', 'Ultra']" label="Quality" /></div>
        <div><UiSelect v-model="sel" :opts="['Low', 'High', 'Ultra']" label="Quality" dis /></div>
      </div>
      <div class="pg jg-states wide">
        <span />
        <b v-for="[c] in COLS" :key="c">{{ c }}</b>
        <span class="muted">Field</span>
        <div v-for="[c, cls] in COLS" :key="c" :class="cls"><UiField :id="`jgs-f${c}`" v-model="q" label="Profile name" /></div>
        <span class="muted">Search</span>
        <div v-for="[c, cls] in COLS" :key="c" :class="cls"><UiSearch v-model="q" label="Search mods" ph="Search mods" /></div>
        <span class="muted">Pick row</span>
        <div v-for="[c, cls] in COLS" :key="c" :class="cls"><UiPickList v-model="pick" :items="item" label="Folders" /></div>
        <span class="muted">List row</span>
        <div v-for="[c, cls] in COLS" :key="c" :class="cls"><UiRows><UiRow name="Copper Fix" :meta="['4 MB']" /></UiRows></div>
      </div>
    </PageStage>
  </section>
</template>

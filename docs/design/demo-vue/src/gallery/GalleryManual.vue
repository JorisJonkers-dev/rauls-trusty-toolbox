<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Gallery: the manual download wizard, working. Built from UiDialog, UiStepper, UiHowSteps, UiFolder, UiSeg, UiGroup and
     UiRow, UiTimeBar, UiModPick and UiWizNav: Start (how it works, the watched folder, the mods), Download (one mod or a
     batch at a time), Done (what was skipped). -->
<script setup lang="ts">
import type { BarSeg, RowParts, RunItem } from '../ui'
import { computed, onBeforeUnmount, reactive, ref } from 'vue'
import {
  pageSlice,
  UiButton,
  UiChip,
  UiDialog,
  UiDownloadRun,
  UiFolder,
  UiGroup,
  UiHowSteps,
  UiJobCard,
  UiModPick,
  UiNextButton,
  UiPager,
  UiPanel,
  UiQuestion,
  UiRow,
  UiSeg,
  UiStageNav,
  UiStatus,
  UiStepper,
  UiTimeBar,
  UiWizNav,
} from '../ui'

type St = '' | 'waiting' | 'found' | 'wrong' | 'skipped'
/* the download run of Setup's Mods step: the mod that needs you now, one waiting for its file, one wrong, the rest */
const RUN: RunItem[] = [
  {
    id: 'a',
    name: 'Copper Fix',
    meta: 'Nexus · 4 MB',
    st: 'done',
    p: null,
  },
  {
    id: 'b',
    name: 'Ridge Sounds',
    meta: 'Nexus · 48 MB',
    st: 'running',
    p: 0.42,
  },
  {
    id: 'b2',
    name: 'Copper Ambience',
    meta: 'example.org · 64 MB',
    st: 'waiting',
    p: null,
  },
  {
    id: 'c',
    name: 'Neon Music',
    meta: 'Nexus · 51 MB',
    st: 'wrong',
    p: null,
  },
  {
    id: 'd',
    name: 'Hand-cut Road Set',
    meta: 'example.org · road-set-1.3.7z · 29 MB',
    st: 'now',
    p: null,
  },
  {
    id: 'e',
    name: 'Oasis Sounds',
    meta: 'example.com · 30 MB',
    st: 'needs',
    p: null,
  },
]
const NAMES = [
  'Copper Fix',
  'Ridge Patch',
  'Neon Bug Fixes',
  'Highway Crash Guard',
  'Oasis Script Fix',
  'Boulder Fix',
  'Rusty Patch',
  "NMC's Texture Pack",
  'Ojo Bueno Texture Pack',
  'Desert Light',
  'Quiet Radio',
  'Canyon Paths',
]
const mods = NAMES.map((name, i) => ({
  name,
  site: i === 1
    ? 'GitHub'
    : 'Mod page',
  size: [
    4,
    4,
    9,
    12,
    14,
    9,
    15,
    120,
    240,
    60,
    8,
    110,
  ][i] ?? 10,
  file: `${name.toLowerCase().replace(/[^a-z0-9]+/g, '-')}-2.${i}.7z`,
}))
const total = mods.reduce((a, m) => a + m.size, 0)
const INTRO: RowParts = {
  lead: '24px',
  meta: ['150px', '80px'],
}
const BATCH: RowParts = {
  lead: '24px',
  meta: ['200px', '120px'],
  acts: '130px',
}
const open = ref(false)
const phase = ref<'intro' | 'mod' | 'done'>('intro')
const mode = ref('one')
const at = ref(0)
const st = reactive<St[]>(mods.map(() => ''))
const page = ref(0)
const size = ref(10)
const timers: number[] = []
function later(ms: number, f: () => void): void {
  timers.push(window.setTimeout(f, ms))
}
onBeforeUnmount(() => timers.forEach(clearTimeout))
const per = computed(() => mode.value === 'one'
  ? 1
  : Number(mode.value))
const batch = computed(() => mods.map((m, i) => ({ ...m, i })).slice(at.value, at.value + per.value))
const unopened = computed(() => batch.value.filter((m) => !st[m.i]))
const got = computed(() => st.filter((s) => s === 'found').length)
const skipped = computed(() => st.filter((s) => s === 'skipped').length)
const segs = computed((): BarSeg[] => [
  ['ok', got.value, 'Downloaded'],
  ['hitch', skipped.value, 'Skipped'],
])
const chip = computed(() => phase.value === 'intro'
  ? undefined
  : phase.value === 'done'
    ? 'All done'
    : per.value === 1
      ? `Mod ${at.value + 1} of ${mods.length}`
      : `Mods ${at.value + 1}–${Math.min(mods.length, at.value + per.value)} of ${mods.length}`)
const settled = computed(() => batch.value.every((m) => st[m.i] === 'found' || st[m.i] === 'skipped'))
function start(): void {
  phase.value = 'mod'
  at.value = 0
  st.fill('')
}
function advance(): void {
  if (at.value + per.value >= mods.length) phase.value = 'done'
  else at.value += per.value
}
function openPage(i: number, wrong = false): void {
  st[i] = 'waiting'
  later(1400, () => {
    if (st[i] !== 'waiting') return
    st[i] = wrong ? 'wrong' : 'found'
    if (!wrong && per.value === 1) later(900, () => i === at.value && advance())
    if (!wrong && per.value > 1 && settled.value) later(900, advance)
  })
}
function pickState(s: St | undefined): 'idle' | Exclude<St, ''> {
  return s || 'idle'
}
function skip(i: number): void {
  st[i] = 'skipped'
  if (per.value === 1) advance()
  else if (settled.value) later(400, advance)
}
function back(): void {
  if (phase.value === 'done') {
    phase.value = 'mod'
    return
  }
  if (at.value === 0) phase.value = 'intro'
  else at.value = Math.max(0, at.value - per.value)
}
const STATUS: Record<St, [string, string]> = {
  '': ['off', 'Not opened'],
  'waiting': ['run', 'Waiting'],
  'found': ['ok', 'Found'],
  'wrong': ['warn', 'Wrong file'],
  'skipped': ['off', 'Skipped'],
}
function status(s: St): [string, string] {
  return STATUS[s]
}
</script>

<template>
  <section class="jg-item">
    <h2>Download run (Setup, Mods)</h2>
    <div class="jg-stage">
      <div class="pg jg-col">
        <UiPanel>
          <UiStepper
            :steps="['Overview', 'Automated downloads', 'Manual downloads', 'Install']" :cur="2" :reach="3"
            label="Stages of getting the mods"
          />
          <UiStepper
            :steps="['Fallout 3', 'TTW file', 'Install', 'Done']" :cur="0" :bad="[0]" :notes="['Not found', 'Found', 'Waiting', 'Waiting']"
            label="Steps with a note under each"
          />
          <UiDownloadRun :items="RUN" note="You open each page, the file is picked up" />
          <UiStageNav label="Stages of getting the mods">
            <template #back><UiButton kind="ghost" icon="back" label="Back" /></template>
            <UiButton kind="ghost" label="Pause" />
            <UiNextButton :ready="true" />
          </UiStageNav>
        </UiPanel>
      </div>
    </div>
  </section>
  <section class="jg-item">
    <h2>Manual download wizard</h2>
    <div class="jg-stage mscroll">
      <div class="pg jg-col">
        <UiJobCard kind="box" title="Installing Beautiful" state="idle" :bar="{ segs: [['ok', 310]], total: 328, left: '310 of 328 installed', right: '18 to download by hand' }">
          <template #action>
            <UiChip :x="got" :of="mods.length" verb="manual" warn />
            <UiButton kind="sec" verb="download" :label="`Download ${mods.length - got} manually`" @click="open = true; phase = 'intro'" />
          </template>
        </UiJobCard>
      </div>
    </div>
    <UiDialog v-if="open" title="Download manually" size="xl" :chip="chip" closable @close="open = false">
      <UiStepper :steps="['Start', 'Download', 'Done']" :cur="phase === 'intro' ? 0 : phase === 'mod' ? 1 : 2" label="Manual download steps" />
      <template v-if="phase === 'intro'">
        <UiHowSteps :steps="[['ext', 'Open the mod page'], ['dl', 'Download the file'], ['search', 'Automated detection']]" />
        <UiFolder id="mdw-watch" label="Waiting for mods to appear in" path="C:\Users\Raul\Downloads" state="ok" />
        <UiSeg v-model="mode" :opts="[['one', 'One at a time'], ['5', '5 at a time'], ['10', '10 at a time']]" label="Open pages" />
        <UiGroup :title="`${mods.length} mods`" :foldable="false" :parts="INTRO">
          <template #chip><span class="muted">{{ total }} MB in total</span></template>
          <UiRow v-for="m in pageSlice(mods, page, size)" :key="m.name" :name="m.name" :meta="[m.site, `${m.size} MB`]">
            <template #lead><UiStatus kind="hand" /></template>
          </UiRow>
        </UiGroup>
        <UiPager v-model:page="page" v-model:size="size" :total="mods.length" />
      </template>
      <template v-else-if="phase === 'mod'">
        <UiTimeBar :label="`${got} of ${mods.length} downloaded`" :segs="segs" :total="mods.length" :counts="skipped ? [['warn', skipped, 'skipped', 'warnc']] : undefined" />
        <UiModPick
          v-if="per === 1 && batch[0]" :name="batch[0].name" :site="batch[0].site === 'GitHub' ? 'GitHub' : 'the mod page'"
          :file="batch[0].file" :meta="`Version 2.${batch[0].i} · ${batch[0].size} MB`" :state="pickState(st[batch[0].i])"
        >
          <UiButton :kind="st[batch[0].i] ? 'sec' : 'primary'" verb="open" :label="st[batch[0].i] ? 'Open page again' : 'Open page'" @click="batch[0] && openPage(batch[0].i, batch[0].i === 2)" />
          <UiButton kind="ghost" label="I already have it, choose file…" @click="batch[0] && (st[batch[0].i] = 'found')" />
        </UiModPick>
        <template v-else>
          <div class="mdwa">
            <UiButton
              :kind="unopened.length ? 'primary' : 'sec'" verb="open" :dis="!unopened.length"
              :label="unopened.length ? `Open ${unopened.length} pages` : 'Pages opened'"
              @click="unopened.forEach((m, k) => later(k * 300, () => openPage(m.i, m.i === 2)))"
            />
            <span class="muted">Download each file; the batch moves on when every file is here.</span>
          </div>
          <UiGroup title="This batch" :foldable="false" :parts="BATCH">
            <UiRow v-for="m in batch" :key="m.name" :name="m.name" :meta="[`${m.site} · ${m.size} MB`, '']" :dim="st[m.i] === 'skipped'">
              <template #lead><UiStatus kind="hand" /></template>
              <template #meta1><UiStatus :kind="status(st[m.i] ?? '')[0]" :label="status(st[m.i] ?? '')[1]" /></template>
              <template #acts>
                <UiButton v-if="st[m.i] === 'wrong'" kind="ghost" sm label="Open again" @click="openPage(m.i)" />
                <UiButton v-if="st[m.i] !== 'found' && st[m.i] !== 'skipped'" kind="ghost" sm label="Skip" @click="skip(m.i)" />
              </template>
            </UiRow>
          </UiGroup>
        </template>
      </template>
      <template v-else>
        <UiTimeBar :label="`${got} of ${mods.length} downloaded`" :segs="segs" :total="mods.length" />
        <UiQuestion icon="ok" :q="`${got} of ${mods.length} downloaded${skipped ? ` · ${skipped} skipped` : ''}`" sub="They wait in your Downloads folder, ready to install." />
        <UiGroup v-if="skipped" title="Skipped" :foldable="false" :parts="{ acts: 'max-content' }">
          <UiRow v-for="(m, i) in mods.filter((_, k) => st[k] === 'skipped')" :key="i" :name="m.name">
            <template #acts><UiButton kind="ghost" sm verb="open" label="Open page" /></template>
          </UiRow>
        </UiGroup>
      </template>
      <template #actions>
        <UiWizNav>
          <template #back><UiButton kind="ghost" icon="back" label="Back" :dis="phase === 'intro'" @click="back" /></template>
          <UiButton v-if="phase === 'intro'" kind="primary" label="Start" trail="chev" @click="start" />
          <UiButton v-else-if="phase === 'done'" kind="primary" verb="install" label="Install now" @click="open = false" />
          <UiButton v-else-if="settled" kind="primary" label="Next" trail="chev" @click="advance" />
          <UiButton v-else kind="sec" label="Skip" @click="per === 1 ? batch[0] && skip(batch[0].i) : batch.forEach((m) => st[m.i] !== 'found' && (st[m.i] = 'skipped')); per > 1 && advance()" />
        </UiWizNav>
      </template>
    </UiDialog>
  </section>
</template>

<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The judge page. Each item is something the gallery does not have yet; each option is drawn with the real components. -->
<script setup lang="ts">
import type { BarSeg } from '../ui'
import { UiBar, UiButton, UiChip, UiField, UiGroup, UiIcon, UiJobCard, UiJobList, UiLink, UiRow, UiStatus, UiSwitch, UiTimeBar } from '../ui'

/* one download run, frozen: file 4 of 259, the current file a third done */
const run = {
  total: 259,
  segs: [
    ['ok', 3],
  ] satisfies BarSeg[],
  pct: 2,
  left: 'File 4 of 259 · Cactus Rocks',
  right: '971 MB of 40.3 GB · 17 MB/s · 38m left',
}
const queued = ['Dusty Textures', 'Sunset Retexture', 'Prospector Surfaces II']
const radii = [
  ['B', '10px'],
]

/* 4. Get the mods: one run of 24 mods, 6 from Nexus by themselves and 18 by hand, the third by-hand mod in front of you */
const getRun = {
  total: 24,
  segs: [
    ['ok', 7],
  ] satisfies BarSeg[],
  pct: 29,
  left: '7 of 24 downloaded',
  right: 'Automatic 5 of 6 · Manual 2 of 18',
}
const getRows: { name: string; meta: string; st: 'ok' | 'nx' | 'now' | 'hand' }[] = [
  { name: 'Rusty Night Lights', meta: 'ModDB · 72 MB', st: 'ok' },
  { name: 'Wasteland Flora Overhaul', meta: 'Nexus · 173 MB', st: 'nx' },
  { name: 'Copper Rocks IV', meta: 'GitHub · copper-rocks-iv-3.2.7z · 38 MB', st: 'now' },
  { name: 'Mesa Night Lights', meta: 'GitHub · 118 MB', st: 'hand' },
  { name: 'Prospector Fog', meta: 'GitHub · 87 MB', st: 'hand' },
]
const dlItems = [
  { name: 'Cactus Rocks', meta: '99 MB of 292 MB · 17 MB/s' },
  ...queued.map((name) => ({ name, meta: '' })),
]
const manBar = {
  total: 18,
  segs: [
    ['ok', 2],
  ] satisfies BarSeg[],
  pct: 11,
  left: '2 of 18 downloaded',
  centre: '',
  right: 'Automatic 5 of 6',
}
</script>

<template>
  <div class="jg">
    <h1>New components to judge</h1>
    <p class="jg-lead">
      These parts are in the demo but not in the approved gallery yet. Each one is shown in three versions, drawn
      with the real components. Decided 2026-12-10: the chosen version of each
      is below and is what the demo uses.
    </p>

    <section class="jg-item">
      <h2>1. Nexus key in Settings, checked by itself</h2>
      <p class="jg-why">
        No Connect button: once you stop typing, the key is checked, and the row turns into your account
        (Premium or Free).
      </p>
      <div class="jg-opt">
        <div class="jg-ol"><b>A, chosen</b><span>the gallery's text field on the right of the row</span></div>
        <div class="jg-stage mscroll">
<div class="pg">
          <UiGroup title="Nexus Mods" arg="j1a" :foldable="false">
            <UiRow name="Automatic downloads" acts aw="320px">
              <template #lead><UiIcon name="dl" /></template>
              <template #sub>Premium accounts download everything by themselves. <UiLink label="Get your key" act="noop" /></template>
              <template #acts>
                <UiField id="j1a" type="password" icon="key" label="Nexus key">
                  <template #trail><UiButton kind="ghost" sm icon="eye" act="noop" title="Show or hide the key" /></template>
                </UiField>
              </template>
            </UiRow>
          </UiGroup>
        </div>
</div>
      </div>
    </section>

    <section class="jg-item">
      <h2>2. Download job card: progress of the file that downloads now</h2>
      <p class="jg-why">The main bar is the whole run. The list holds every file, scrolls, and follows the file that starts.</p>
      <div class="jg-opt">
        <div class="jg-ol"><b>A, chosen</b><span>every file in a list that scrolls; the current file has its own bar, size and speed</span></div>
        <div class="jg-stage mscroll">
<div class="pg">
          <UiJobCard kind="dl" title="Downloading Beautiful" :bar="run">
            <template #action><UiButton kind="ghost" label="Cancel" act="noop" /></template>
            <UiJobList :items="dlItems" :cur="0" label="Files of this download">
              <template #end="{ index }">
                <UiBar v-if="index === 0" :p="0.34" />
                <UiStatus v-else kind="wait" label="Queued" />
              </template>
            </UiJobList>
          </UiJobCard>
        </div>
</div>
      </div>
    </section>

    <section class="jg-item">
      <h2>3. Group container corners</h2>
      <p class="jg-why">The outer container of a group is rounded; its header and rows stay square. Which radius?</p>
      <div v-for="[l, r] in radii" :key="l" class="jg-opt">
        <div class="jg-ol"><b>{{ l }}, chosen</b><span>{{ r }}</span></div>
        <div class="jg-stage mscroll">
<div class="pg" :style="{ '--grp-r': r }">
          <UiGroup title="Characters" :arg="`j3${l}`">
            <template #chip><UiChip :x="0" :of="40" verb="installed" /></template>
            <template #ctl><UiSwitch :on="true" act="noop" label="All mods in Characters" /></template>
            <UiRow name="Fallout Character Overhaul" :meta="['1.2']" :mw="['60px']" sw>
              <template #sw><UiSwitch :on="true" act="noop" label="Fallout Character Overhaul" /></template>
            </UiRow>
            <UiRow name="Better Beards" :meta="['3.0']" :mw="['60px']" sw>
              <template #sw><UiSwitch act="noop" label="Better Beards" /></template>
            </UiRow>
          </UiGroup>
        </div>
</div>
      </div>
    </section>

    <section class="jg-item">
      <h2>4. Get the mods</h2>
      <p class="jg-why">
        One run for every missing mod: Nexus mods download by themselves, the others need you to open their page. Each
        version is built only from approved components.
      </p>
      <div class="jg-opt">
        <div class="jg-ol">
<b>A</b><span>a dialog with the job card: every mod in one list, the one that needs you has its
          buttons in its row</span>
</div>
        <div class="jg-stage mscroll">
<div class="pg">
<div class="jg-dlg">
          <UiJobCard kind="dl" title="Getting the mods of Beautiful" :bar="getRun">
            <template #action><UiButton kind="ghost" label="Close" act="noop" /></template>
            <UiJobList :items="getRows" :cur="2" label="Mods of this run" end-width="360px">
              <template #end="{ item }">
                <UiStatus v-if="item.st === 'ok'" kind="ok" label="Downloaded" />
                <UiBar v-else-if="item.st === 'nx'" :p="0.6" />
                <template v-else-if="item.st === 'now'">
                  <UiButton kind="primary" sm icon="ext" label="Open page" act="noop" />
                  <UiButton kind="ghost" sm icon="folder" label="Choose file" act="noop" />
                  <UiButton kind="ghost" sm label="Skip" act="noop" />
                </template>
                <UiStatus v-else kind="wait" label="Needs you" />
              </template>
            </UiJobList>
          </UiJobCard>
        </div>
</div>
</div>
      </div>
      <div class="jg-opt">
        <div class="jg-ol"><b>B</b><span>a dialog, one mod at a time, drawn as a group of rows</span></div>
        <div class="jg-stage mscroll">
<div class="pg">
<div class="jg-dlg">
          <div class="jg-dh"><b>Get the mods</b><UiStatus kind="run" label="Mod 3 of 18" /></div>
          <UiTimeBar v-bind="manBar" />
          <UiGroup title="Copper Rocks IV" arg="j4b" :foldable="false">
            <UiRow name="File to pick" sub="copper-rocks-iv-3.2.7z">
              <template #lead><UiIcon name="box" /></template>
            </UiRow>
            <UiRow name="On GitHub" sub="Version 3.2 · 38 MB" acts>
              <template #lead><UiIcon name="ext" /></template>
              <template #acts><UiButton kind="primary" sm icon="ext" label="Open page" act="noop" /></template>
            </UiRow>
            <UiRow name="Watching Downloads" sub="It moves on by itself when the file is here" acts>
              <template #lead><UiStatus kind="run" /></template>
              <template #acts><UiButton kind="ghost" sm icon="folder" label="Choose file" act="noop" /></template>
            </UiRow>
          </UiGroup>
          <div class="jg-df">
<UiButton kind="ghost" icon="back" label="Back" act="noop" /><span class="jg-sp" />
            <UiButton kind="sec" label="Skip" act="noop" />
</div>
        </div>
</div>
</div>
      </div>
      <div class="jg-opt">
        <div class="jg-ol">
<b>C</b><span>no dialog: the job card of A sits in the Setup step itself, where the totals are
          now</span>
</div>
        <div class="jg-stage mscroll">
<div class="pg">
          <UiJobCard kind="dl" title="Getting the mods of Beautiful" :bar="getRun">
            <template #action><UiButton kind="ghost" label="Pause" act="noop" /></template>
            <UiJobList :items="getRows" :cur="2" label="Mods of this run" end-width="360px">
              <template #end="{ item }">
                <UiStatus v-if="item.st === 'ok'" kind="ok" label="Downloaded" />
                <UiBar v-else-if="item.st === 'nx'" :p="0.6" />
                <template v-else-if="item.st === 'now'">
                  <UiButton kind="primary" sm icon="ext" label="Open page" act="noop" />
                  <UiButton kind="ghost" sm icon="folder" label="Choose file" act="noop" />
                  <UiButton kind="ghost" sm label="Skip" act="noop" />
                </template>
                <UiStatus v-else kind="wait" label="Needs you" />
              </template>
            </UiJobList>
          </UiJobCard>
        </div>
</div>
      </div>
    </section>
  </div>
</template>

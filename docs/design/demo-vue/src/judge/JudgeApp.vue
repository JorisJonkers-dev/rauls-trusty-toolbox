<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The judge page. Each item is something the gallery does not have yet; each option is drawn with the real components. -->
<script setup lang="ts">
import { UiBar, UiButton, UiChip, UiField, UiGroup, UiIcon, UiJobCard, UiLink, UiRow, UiSearch, UiStatus, UiSwitch } from '../ui'

/* one download run, frozen: file 4 of 259, the current file a third done */
const run = {
  kind: 'download',
  total: 259,
  segs: [
    ['ok', 3],
  ],
  pct: 2,
  still: true,
  left: 'File 4 of 259 · Cactus Rocks',
  right: '971 MB of 40.3 GB · 17 MB/s · 38m left',
}
const runInline = { ...run, left: 'File 4 of 259 · Cactus Rocks, 34 %' }
const queued = ['Dusty Textures', 'Sunset Retexture', 'Prospector Surfaces II']
const radii = [
  ['A', '6px'],
  ['B', '10px'],
  ['C', '3px'],
]
</script>

<template>
  <div class="jg">
    <h1>New components to judge</h1>
    <p class="jg-lead">
      These parts are in the demo but not in the approved gallery yet. Each one is shown in three versions, drawn
      with the real components. Tell me the letter you want for each; the chosen one moves into the gallery
      and the others go.
    </p>

    <section class="jg-item">
      <h2>1. Nexus key in Settings, checked by itself</h2>
      <p class="jg-why">
        No Connect button: once you stop typing, the key is checked, and the row turns into your account
        (Premium or Free).
      </p>
      <div class="jg-opt">
        <div class="jg-ol"><b>A</b><span>the gallery's text field on the right of the row</span></div>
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
      <div class="jg-opt">
        <div class="jg-ol"><b>B</b><span>the field across the row, under its text</span></div>
        <div class="jg-stage mscroll">
<div class="pg">
          <UiGroup title="Nexus Mods" arg="j1b" :foldable="false">
            <UiRow name="Automatic downloads" sub="Premium accounts download everything by themselves.">
              <template #lead><UiIcon name="dl" /></template>
              <template #extra>
                <UiField id="j1b" type="password" icon="key" label="Paste your Nexus key" hint="Your key is on your Nexus account page, under API keys.">
                  <template #trail><UiButton kind="ghost" sm icon="eye" act="noop" title="Show or hide the key" /></template>
                </UiField>
              </template>
            </UiRow>
          </UiGroup>
        </div>
</div>
      </div>
      <div class="jg-opt">
        <div class="jg-ol"><b>C</b><span>a compact field like the search field, in the row</span></div>
        <div class="jg-stage mscroll">
<div class="pg">
          <UiGroup title="Nexus Mods" arg="j1c" :foldable="false">
            <UiRow name="Automatic downloads" acts aw="300px">
              <template #lead><UiIcon name="dl" /></template>
              <template #sub>Premium accounts download everything by themselves. <UiLink label="Get your key" act="noop" /></template>
              <template #acts><UiSearch label="Nexus key" ph="Paste your Nexus key" input="noop" k="j1c" /></template>
            </UiRow>
          </UiGroup>
        </div>
</div>
      </div>
    </section>

    <section class="jg-item">
      <h2>2. Download job card: progress of the file that downloads now</h2>
      <p class="jg-why">The main bar is the whole run; this shows how far the current file is.</p>
      <div class="jg-opt">
        <div class="jg-ol"><b>A</b><span>a second bar under the main bar, with the file's name, size and speed</span></div>
        <div class="jg-stage mscroll">
<div class="pg">
          <UiJobCard kind="dl" title="Downloading Beautiful" :bar="run">
            <template #action><UiButton kind="ghost" label="Cancel" act="noop" /></template>
            <UiRow name="Cactus Rocks" :meta="['99 MB of 292 MB · 17 MB/s']" :mw="['220px']" bar bw="260px">
              <template #bar><UiBar :p="0.34" /></template>
            </UiRow>
            <UiRow v-for="q in queued" :key="q" :name="q" :meta="['']" :mw="['220px']" bar bw="260px">
              <template #bar><UiStatus kind="wait" label="Queued" /></template>
            </UiRow>
          </UiJobCard>
        </div>
</div>
      </div>
      <div class="jg-opt">
        <div class="jg-ol"><b>B</b><span>the file's bar only in the first queue row, the same row as the queued files</span></div>
        <div class="jg-stage mscroll">
<div class="pg">
          <UiJobCard kind="dl" title="Downloading Beautiful" :bar="run">
            <template #action><UiButton kind="ghost" label="Cancel" act="noop" /></template>
            <UiRow name="Cactus Rocks" bar bw="200px" :meta="['34 %']" :mw="['60px']">
              <template #lead><UiStatus kind="run" /></template>
              <template #bar><UiBar :p="0.34" /></template>
            </UiRow>
            <UiRow v-for="q in queued" :key="q" :name="q" bar bw="200px" :meta="['']" :mw="['60px']">
              <template #lead><UiStatus kind="wait" /></template>
              <template #bar><UiStatus kind="wait" label="Queued" /></template>
            </UiRow>
          </UiJobCard>
        </div>
</div>
      </div>
      <div class="jg-opt">
        <div class="jg-ol"><b>C</b><span>no second bar: the file's percent in the main bar's label</span></div>
        <div class="jg-stage mscroll">
<div class="pg">
          <UiJobCard kind="dl" title="Downloading Beautiful" :bar="runInline">
            <template #action><UiButton kind="ghost" label="Cancel" act="noop" /></template>
            <UiRow v-for="q in queued" :key="q" :name="q" :meta="['']" :mw="['10px']" tags tw="120px">
              <template #tags><UiStatus kind="wait" label="Queued" /></template>
            </UiRow>
          </UiJobCard>
        </div>
</div>
      </div>
    </section>

    <section class="jg-item">
      <h2>3. Group container corners</h2>
      <p class="jg-why">The outer container of a group is rounded; its header and rows stay square. Which radius?</p>
      <div v-for="[l, r] in radii" :key="l" class="jg-opt">
        <div class="jg-ol"><b>{{ l }}</b><span>{{ r }}</span></div>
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
  </div>
</template>

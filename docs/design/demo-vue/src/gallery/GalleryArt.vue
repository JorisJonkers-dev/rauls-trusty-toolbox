<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Gallery: progress in every kind, stat tiles and the legend; the drawings: location pictures, the LOD picture,
     the history chart, the sparkline and the welcome mark. -->
<script setup lang="ts">
import type { ChartMark, ChartRun } from '../ui/UiChart.vue'
import { onBeforeUnmount, ref } from 'vue'
import {
  UiBanner,
  UiBar,
  UiButton,
  UiCatCard,
  UiCatGrid,
  UiChart,
  UiJobCard,
  UiJobList,
  UiLegend,
  UiLodHero,
  UiPicture,
  UiSpark,
  UiStatTiles,
  UiTimeBar,
  UiWelcomeMark,
} from '../ui'

const runs: ChartRun[] = [68, 71, 70, 64, 66, 74, 73, 75].map((avg, i) => ({
  avg,
  low: avg - 20 - (i % 3) * 3,
  tip: `Run ${i + 1}: ${avg} fps`,
  label: `Version ${17 + i}`,
  cur: i === 7,
}))
const marks: ChartMark[] = [
  { after: 2, kind: 'ev', tip: 'Version changed: added Ojo Bueno' },
  { after: 4, kind: 'ch', tip: 'Settings changed: shadows high' },
]
const files = Array.from({ length: 40 }, (_, i) => ({ name: `File ${i + 1} · ${[
  'Frontier Signs',
  'NMC Texture Pack',
  'Cactus Rocks',
  'Ojo Bueno',
][i % 4]}`, meta: `${(i * 37) % 900 + 20} MB` }))
const live = ref(0)
let timer = 0
function demo(): void {
  live.value = 0
  clearInterval(timer)
  timer = window.setInterval(() => {
    live.value = Math.min(60, live.value + 1)
    if (live.value >= 60) clearInterval(timer)
  }, 250)
}
onBeforeUnmount(() => clearInterval(timer))
const places = [
  'town',
  'city',
  'ruins',
  'dam',
  'water',
  'rocks',
  'lodge',
  'mountain',
  'solar',
  'vault',
  'dome',
  'monument',
]
</script>

<template>
  <section class="jg-item">
    <h2>Time bars and job bars</h2>
    <div class="jg-stage mscroll">
      <div class="pg jg-col">
        <UiTimeBar :segs="[['ok', 16]]" :total="40" left="File 17 of 40 · Frontier Signs" right="3.8 of 9.6 GB · 12 MB/s · 2m 20s left" />
        <UiTimeBar label="Installing mods" :segs="[['ok', 17]]" :total="60" left="Mod 18 of 60 · Ojo Bueno" right="1m 20s left" />
        <UiTimeBar label="Building LOD" ind left="Objects" right="estimating" />
        <UiTimeBar :segs="[['ok', 30]]" :total="100" left="Downloading NMC Texture Pack" centre="30 of 100" right="3.8 of 9.6 GB · 2 min left" />
        <UiTimeBar label="Installing mods" :segs="[['ok', live]]" :total="60" :left="`Mod ${live + 1} of 60`" :right="live ? `${Math.ceil((60 - live) / 4)}s left` : 'estimating'" />
        <UiButton verb="run" sm label="Start demo" @click="demo" />
        <UiTimeBar :segs="[['ok', 54], ['hitch', 6]]" :total="100" :counts="[['ok', 54, 'installed'], ['warn', 6, 'skipped', 'warnc']]" />
        <UiTimeBar :segs="[['ok', 100]]" :total="100" left="Done" right="12 min" />
        <UiTimeBar :segs="[['ok', 80], ['fail', 3]]" :total="100" incomplete left="Stopped" right="83 of 100" />
        <UiBar :p="0.6" /><UiBar :segs="[['ok', 12, 'Installed'], ['ready', 5, 'Ready'], ['hitch', 2, 'Manual'], ['fail', 1, 'Failed']]" :total="30" />
        <UiLegend :items="[['ok', 12, 'Installed'], ['ready', 5, 'Not installed'], ['dl', 8, 'To download'], ['hand', 2, 'Manual'], ['fail', 1, 'Failed']]" />
        <UiStatTiles :tiles="[['Average', '74 fps', 'okc'], ['1 % low', '47 fps'], ['To download', 287, 'warnc'], ['Failed', 2, 'errc']]" />
        <UiBanner kind="info" icon="info" title="LOD is out of date" text="3 mods changed since the last build."><UiButton verb="rebuild" sm /></UiBanner>
      </div>
    </div>
  </section>

  <section class="jg-item">
    <h2>Job cards: a scrolling file list that follows the current file</h2>
    <div class="jg-stage mscroll">
      <div class="pg jg-col">
        <UiJobCard kind="dl" title="Downloading Beautiful" :bar="{ segs: [['ok', 16]], total: 40, left: 'File 17 of 40', right: '2m 20s left' }">
          <template #action><UiButton verb="stop" kind="ghost" sm /></template>
          <UiJobList :items="files" :cur="16" label="Files" />
        </UiJobCard>
        <UiJobCard kind="refresh" title="Updating the engine to 0.25.0" note="The game keeps running on 0.24.0 until the next start." :bar="{ segs: [['ok', 40]], total: 100, left: 'Step 2 of 4 · Checking the download', right: '3s left' }" />
      </div>
    </div>
  </section>

  <section class="jg-item">
    <h2>Catalog grid</h2>
    <div class="jg-stage mscroll">
      <div class="pg">
        <UiCatGrid>
          <UiCatCard icon="mods" title="Beautiful" desc="Tale of Two Wastelands with textures, light and weather turned up." meta="328 mods · 96 GB" done>
            <UiButton kind="ghost" sm label="Added" dis />
          </UiCatCard>
          <UiCatCard icon="bolt" title="Lean" desc="Fixes and performance only." meta="42 mods · 4 GB"><UiButton verb="add" sm /></UiCatCard>
          <UiCatCard icon="lod" title="Viva" desc="New Vegas only, the full look." meta="210 mods · 60 GB"><UiButton verb="add" sm /></UiCatCard>
        </UiCatGrid>
      </div>
    </div>
  </section>

  <section class="jg-item">
    <h2>Drawings</h2>
    <div class="jg-stage mscroll">
      <div class="pg jg-pics">
        <UiPicture v-for="k in places" :key="k" :kind="k" :look="k.length % 2 === 0" :trees="k.length > 4" q="balanced" :label="k" :caption="k" />
        <UiPicture kind="ruinsdc" dc look trees q="high" label="Capital Wasteland" caption="Capital Wasteland, high" />
        <UiPicture kind="town" q="performance" label="Performance" caption="Performance LOD" />
      </div>
      <div class="pg jg-col">
        <UiLodHero st="ok" q="high" head="LOD matches your mods" sub="Built 2 days ago, high quality." />
        <UiLodHero st="stale" q="balanced"><b>LOD is out of date</b><p class="muted">3 mods changed.</p><UiButton verb="rebuild" /></UiLodHero>
        <UiLodHero st="building" q="performance" head="Building distant land" />
        <UiLodHero st="never" q="balanced"><b>No LOD yet</b><p class="muted">Far views show the plain game.</p><UiButton verb="run" label="Build LOD" kind="primary" /></UiLodHero>
        <UiChart :runs="runs" :marks="marks" label="Benchmark history" />
        <UiChart :runs="[]" label="Benchmark history: empty" />
        <UiChart :runs="runs.slice(0, 1)" label="Benchmark history: one run" />
        <UiSpark :vals="runs.map((r) => r.avg)" label="Average fps of the last 8 runs" :tips="runs.map((r) => r.tip)" />
        <UiWelcomeMark />
      </div>
    </div>
  </section>
</template>

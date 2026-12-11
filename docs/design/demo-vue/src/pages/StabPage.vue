<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Stability, built only from the shared components. Overview: the state of the last run (or the running test), four
     tiles, the load time per location (a bar opens that location's log under the chart) and the locations with
     problems. Locations: every location in a sortable table. Log: the whole log. History: the runs of this profile. -->
<script setup lang="ts">
import type { BarItem, ListState, LogLine, MenuItem, RowParts, TimeBar } from '../ui'
import { computed, ref, watch } from 'vue'
import { act, G, inp, tick } from '../bridge'
import { clockBar, jobOf } from '../parts/jobs'
import { stabProf, suiteOf } from '../parts/stab'
import {
  hit,
  newList,
  pageSlice,
  sortRows,
  UiBarChart,
  UiButton,
  UiColumns,
  UiEmpty,
  UiFilterBar,
  UiJobCard,
  UiLog,
  UiPage,
  UiPageBar,
  UiPager,
  UiRow,
  UiRows,
  UiRunSplit,
  UiSection,
  UiStateHero,
  UiStatTiles,
  UiStatus,
  UiTag,
} from '../ui'

/* the locations table: a mark, the name with its region, the load time and the hitches, on one grid with its header */
const PLACES: RowParts = {
  lead: '24px',
  meta: ['100px', '90px'],
}
/* the history: a result mark, the profile and version, the current tag, the date, the test, the time and the result */
const RUNS: RowParts = {
  lead: '24px',
  tags: '90px',
  meta: ['100px', '110px', '80px', '110px'],
}

const places = ref<ListState>(newList())
const runs = ref<ListState>(newList({ s: 't', d: 'desc' }))
const page = ref(0)
const size = ref(10)
watch(runs, () => {
  page.value = 0
})

function line(l: { k: 'info' | 'warn' | 'err'; tm: string; t: string; d: string }): LogLine {
  return {
    tm: l.tm,
    level: l.k,
    text: l.t,
    detail: l.d,
  }
}
function hitchText(n: number): string {
  return `${n} hitch${n === 1
    ? ''
    : 'es'}`
}

const v = computed(() => {
  tick()
  const { U } = G
  const p = stabProf()
  if (!p) return null
  const pl = G.stabPlaces(p)
  const log = G.testLog(p)
  const last = p.stab.at(-1)
  const stn = G.stableNow(p)
  const suites = G.STAB_SUITES
  const bad = (x: { issue: boolean; h: number }): boolean => x.issue || x.h > 1
  const probs = pl.filter(bad)
  const hitches = pl.reduce((a, x) => a + x.h, 0)
  const avg = (pl.reduce((a, x) => a + x.s, 0) / (pl.length || 1)).toFixed(1)
  const crashes = last
    ? last.crashes ?? (last.ok
      ? 0
      : 1)
    : 0
  const suiteName = (k: string | undefined): string => suites[k ?? 'ext']?.name ?? 'Test'
  /* the run in progress */
  const j = jobOf(`stab:${p.id}`)
  const n = j
    ? suites[suiteOf(j)]?.places ?? 1
    : 0
  const at = j
    ? Math.min(n, Math.floor(j.p * n) + 1)
    : 0
  const h = j
    ? Math.floor(j.p * 3)
    : 0
  const bar: TimeBar | null = j
    ? {
        ...clockBar(
          j,
          j.p < 0.9
            ? `Loading location ${at} of ${n} · ${G.PLACES[at % G.PLACES.length]?.[1] ?? 'Goodsprings'}`
            : 'Saving and reloading',
        ),
        segs: [
          [
            'ok',
            Math.max(0, Math.round(j.p * 100) - Math.round(h / n * 100)),
          ],
          [
            'hitch',
            Math.round(h / n * 100),
          ],
        ],
        counts: [
          [
            'ok',
            Math.max(0, Math.floor(j.p * n) - h),
            'loaded',
            'ok',
          ],
          ['warn', h, 'hitches', 'warn'],
          ['x', 0, 'failed', 'err'],
        ],
        skipLabel: '',
      }
    : null
  /* the log of the location picked in the chart, or what the run measured there */
  const pk = pl.find((x) => x.n === U.stabPick)
  const own = pk
    ? log.filter((l) => `${l.t} ${l.d}`.includes(pk.n))
    : []
  const pickLines: LogLine[] = pk
    ? (own.length
        ? own.map(line)
        : [
            { tm: '', level: 'info', text: `Loaded ${pk.n} in ${pk.s} s` },
            {
              tm: '',
              level: pk.h > 1
                ? 'warn'
                : 'info',
              text: `${hitchText(pk.h)} over 100 ms at ${pk.n}`,
            },
          ])
    : []
  const q = (U.logQ ?? '').toLowerCase()
  const only = !!U.logWarnOnly
  const shown = log.filter((l) => (!only || l.k !== 'info') && (!q || `${l.t}${l.d}`.toLowerCase().includes(q)))
  /* a dot on the Log tab when the log has something to read */
  const notes = G.NOTES().filter((x) => x.tab === 'stab:l')
  const sev = notes.some((x) => x.sev === 'err')
    ? 'err' as const
    : 'warn' as const
  const dots = notes.length
    ? {
        l: {
          sev,
          why: `${notes.length} ${sev === 'err'
            ? 'problem'
            : 'warning'}${notes.length === 1
            ? ''
            : 's'}: ${notes.map((x) => x.text).join('; ')}`,
        },
      }
    : {}
  /* the locations table */
  const rows = sortRows(pl, places.value, {
    name: (x) => x.n,
    time: (x) => x.s,
    hitch: (x) => x.h,
  })
  /* the history */
  const vid = runs.value.x.v ?? 'all'
  const all = p.stab.slice().reverse()
  const name = (r: { vid?: string | null | undefined }): string => {
    const ver = p.versions.find((x) => x.id === r.vid)
    return `${p.name} · ${ver
      ? G.vName(ver)
      : 'earlier'}`
  }
  const picked = sortRows(
    vid === 'all'
      ? all
      : all.filter((r) => r.vid === vid),
    runs.value,
    {
      t: (r) => r.t,
      name,
    },
  )
  const hist = picked.filter((r) => hit(runs.value.q, name(r)))
  const vopts: [string, string][] = [
    ['all', 'All versions'],
    ...p.versions.slice().sort((a, b) => b.t - a.t).map((x): [string, string] => [
      x.id,
      `${G.vName(x)}${x.id === p.cur
        ? ' (current)'
        : ''}`,
    ]),
  ]
  const tiles: [string, string | number, string, string][] = [
    [
      'Locations loaded',
      `${pl.length} / ${pl.length}`,
      'okc',
      'ok',
    ],
    [
      'Hitches',
      hitches,
      hitches ? 'warnc' : 'okc',
      'warn',
    ],
    [
      'Crashes',
      crashes,
      crashes ? 'errc' : 'okc',
      'err',
    ],
    [
      'Average load',
      `${avg} s`,
      'muted',
      'clock',
    ],
  ]
  const suiteItems: MenuItem[] = Object.entries(suites).map(([k, s]) => ({
    label: `${s.name} · about ${s.mins} min`,
    icon: k === 'ext'
      ? 'shield'
      : 'bolt',
    note: k === 'ext'
      ? 'Every location, then travel and reload'
      : 'A quick pass over key locations',
    run: () => act('stabRun', k),
  }))
  const cur = U.ptab?.stab
  const tab = ['o', 'p', 'l', 'h'].includes(cur ?? '')
    ? cur ?? 'o'
    : 'o'
  return {
    tab,
    id: p.id,
    running: !!j,
    bar,
    suite: U.stabSuite || 'rapid',
    runName: j
      ? suiteName(suiteOf(j))
      : '',
    suiteName: suites[U.stabSuite || 'rapid']?.name ?? 'Rapid',
    suiteItems,
    dots,
    state: stn
      ? (probs.length
          ? 'Stable with warnings'
          : 'Stable')
      : last && !last.ok
        ? 'Crashed'
        : 'Not tested',
    tone: stn && !probs.length
      ? 'ok' as const
      : 'warn' as const,
    sub: last
      ? `${G.fdate(last.t)} · ${suiteName(last.suite)} · ${last.mins} min${last.ok
        ? ` · ${last.hitches} hitches`
        : ''}${stn && probs.length
        ? ` · ${G.plural(probs.length, 'location')} with problems`
        : ''}`
      : '',
    tiles,
    bars: pl.map((x): BarItem => ({
      id: x.n,
      value: x.s,
      label: `${x.n}, ${x.s} seconds, ${x.h} hitches`,
      tip: `${x.n} · ${x.s} s · ${hitchText(x.h)}${x.issue
        ? ' · slow or warned'
        : ''} · click for its log`,
      tone: bad(x)
        ? 'warn'
        : undefined,
      selected: U.stabPick === x.n,
    })),
    pick: pk
      ? { n: pk.n, title: `${pk.n} · ${pk.s} s · ${hitchText(pk.h)}`, lines: pickLines }
      : null,
    probs: probs.map((x) => ({
      n: x.n,
      why: x.issue
        ? 'Slow location load or a warning in the log'
        : `${x.h} hitches`,
    })),
    count: pl.length,
    rows,
    log: shown.map(line),
    logQ: U.logQ ?? '',
    only,
    runsCount: p.stab.length,
    hist: pageSlice(hist, page.value, size.value).map((r) => ({
      ok: r.ok,
      name: name(r),
      cur: r.vid === p.cur,
      date: G.fdate(r.t),
      suite: suiteName(r.suite),
      mins: r.mins
        ? `${r.mins} min`
        : '',
      result: r.ok
        ? `${r.hitches ?? 0} hitches`
        : 'Crashed',
      key: `${r.t}`,
    })),
    histTotal: hist.length,
    histAll: all.length,
    vopts,
  }
})
</script>

<template>
  <UiPage v-if="v" id="stab">
    <template #bar>
      <UiPageBar
        icon="shield" title="Stability" :tab="v.tab"
        :tabs="[['o', 'Overview'], ['p', 'Locations', v.count], ['l', 'Log', undefined, v.dots.l], ['h', 'History', v.runsCount]]"
        @update:tab="act('ptab', `stab:${$event}`)"
      >
        <template #actions>
          <UiButton v-if="v.running" kind="ghost" label="Cancel" act="cancelJob" :arg="`stab:${v.id}`" />
          <UiRunSplit
            v-else :items="v.suiteItems" :title="`Run the ${v.suiteName} test`"
            menu-title="Choose Rapid or Extended" @run="act('stabRun', v.suite)"
          />
        </template>
      </UiPageBar>
    </template>

    <template v-if="v.tab === 'o'">
      <UiJobCard v-if="v.bar" kind="shield" :title="`${v.runName} stability test`" :bar="v.bar" />
      <UiStateHero v-else :icon="v.tone" :tone="v.tone" :title="v.state" :sub="v.sub" />
      <UiStatTiles :tiles="v.tiles" />
      <UiSection title="Load time per location" card>
        <UiBarChart :items="v.bars" label="Load time per location" @pick="act('stabPick', $event)" />
        <UiLog
          v-if="v.pick" short closable :title="v.pick.title" :lines="v.pick.lines"
          :label="`Log of ${v.pick.n}`" @close="act('stabPick', v.pick.n)"
        />
      </UiSection>
      <UiSection title="Locations with problems">
        <UiRows v-if="v.probs.length">
          <UiRow v-for="x in v.probs" :key="x.n" :parts="{ lead: '24px', meta: ['320px'] }" :name="x.n" :meta="[x.why]">
            <template #lead><UiStatus kind="warn" /></template>
          </UiRow>
        </UiRows>
        <UiStatus v-else kind="ok" :label="`No problems in ${v.count} locations`" />
      </UiSection>
    </template>

    <template v-else-if="v.tab === 'p'">
      <UiColumns
        v-model="places" :parts="PLACES"
        :cols="{ name: { label: 'Location', sort: 'name' }, meta0: { label: 'Load', sort: 'time' }, meta1: { label: 'Hitches', sort: 'hitch' } }"
      />
      <UiRows>
        <UiRow v-for="x in v.rows" :key="x.n" :parts="PLACES" :name="x.n" :note="x.reg" :meta="[`${x.s} s`, `${x.h}`]">
          <template #lead><UiStatus :kind="x.issue ? 'warn' : 'ok'" /></template>
        </UiRow>
      </UiRows>
    </template>

    <template v-else-if="v.tab === 'l'">
      <UiLog
        search tall :lines="v.log" label="Full log" :q="v.logQ" :only="v.only"
        @update:q="inp('logQ', $event ?? '')" @update:only="act('logWarnOnly')"
      />
    </template>

    <template v-else>
      <UiFilterBar
        v-model="runs" :search="false" :sels="[['v', 'Version', v.vopts]]" :count="[v.histTotal, v.histAll]" noun="run"
      />
      <UiColumns
        v-model="runs" :parts="RUNS"
        :cols="{
          name: { label: 'Profile · Version', sort: 'name' },
          meta0: { label: 'Date', sort: 't' },
          meta1: { label: 'Test' },
          meta2: { label: 'Time' },
          meta3: { label: 'Result' },
        }"
      />
      <UiRows>
        <UiRow
          v-for="r in v.hist" :key="r.key" :parts="RUNS" :name="r.name"
          :meta="[r.date, r.suite, r.mins, r.result]"
        >
          <template #lead><UiStatus :kind="r.ok ? 'ok' : 'err'" /></template>
          <template #tags><UiTag v-if="r.cur" label="current" tone="acc" /></template>
        </UiRow>
      </UiRows>
      <UiEmpty v-if="!v.hist.length" text="No runs of this version." />
      <UiPager v-model:page="page" v-model:size="size" :total="v.histTotal" />
    </template>
  </UiPage>
</template>

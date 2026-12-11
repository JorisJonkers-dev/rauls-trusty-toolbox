<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Setup, Mods: getting the mods of the chosen profile, in the card every step uses. The work has stages, shown at the
     top of the card and open to go back to: Set up (the Nexus key, TTW, and how many mods come each way), Automatic
     (Nexus Premium downloads), Manual (pages the person opens), Install. Back and Next move through the stages first,
     then through Setup. Next does the stage's work: Set up starts the downloads, Install installs, and once every mod
     is in it goes on. Skip goes on without them. -->
<script setup lang="ts">
import type { RowParts, RunItem } from '../ui'
import { computed, ref, watch } from 'vue'
import { act, G, inp, tick } from '../bridge'
import { UiButton, UiDownloadRun, UiField, UiNextButton, UiNotice, UiPanel, UiRow, UiRows, UiStatus, UiStepper, UiTimeBar, UiWizNav } from '../ui'

interface Stage { id: string; label: string; state: 'done' | 'run' | 'todo'; n?: string | undefined; dis?: boolean | undefined }

const PARTS: RowParts = {
  lead: '24px',
  meta: ['56px', '120px'],
}
const tried = ref(false)
const key = ref('')
const v = computed(() => {
  tick()
  const W = G.S.wiz
  const L = G.wizListOf(W)
  if (!L) return null
  const p = G.wizTargetOf(W)
  const c = G.mlCounts(L, p)
  const prem = G.nxPremium()
  const auto = prem
    ? G.mdwAuto(L).length
    : 0
  const hand = G.mdwIds(L, prem ? 'rest' : 'nokey').length
  const run = G.mlRun()
  const running = !!run && run.list === L.id && run.state === 'running'
  const n = G.nxState()
  return {
    L,
    c,
    auto,
    hand,
    get: auto + hand,
    ready: c.ready - c.failed - c.asks,
    left: G.wizModsLeft(),
    need: G.mlNeedsTtw(L, p),
    ttwIn: !!G.S.g.ttwInstalled,
    running,
    runP: running && run
      ? run.i / Math.max(1, run.queue.length)
      : null,
    hasKey: G.nxHas(),
    replacing: !!G.NX.replacing,
    plan: n.check === 'premium'
      ? 'Premium'
      : n.check === 'free'
        ? 'Free'
        : n.check ? 'Not checked' : 'Key saved',
    run: G.wizGetModel(L),
  }
})
/* Change key starts from an empty field */
watch(() => v.value?.replacing, (r) => {
  if (r) key.value = ''
})
const stage = ref('setup')
/* a download stage stays once it was there, also after its mods are in */
const had = ref({ auto: false, manual: false })
const settled = (x: RunItem): boolean => x.st === 'done' || x.st === 'skipped'
const part = computed(() => {
  const items = v.value?.run?.items ?? []
  const of = (auto: boolean): RunItem[] => items.filter((x) => !!x.auto === auto)
  return {
    auto: of(true),
    manual: of(false),
  }
})
watch(() => [
  v.value?.auto ?? 0,
  v.value?.hand ?? 0,
  part.value.auto.length,
  part.value.manual.length,
], ([a, h, ra, rm]) => {
  if (a || ra) had.value.auto = true
  if (h || rm) had.value.manual = true
}, { immediate: true })
function dlStage(id: 'auto' | 'manual', label: string): Stage {
  const xs = part.value[id]
  const n = xs.filter(settled).length
  const run = xs.some((x) => x.st === 'running' || x.st === 'waiting')
  const left = id === 'auto'
    ? (v.value?.auto ?? 0)
    : (v.value?.hand ?? 0)
  return {
    id,
    label,
    state: xs.length
      ? (n === xs.length
          ? 'done'
          : run ? 'run' : 'todo')
      : left ? 'todo' : 'done',
    n: xs.length
      ? `${n} of ${xs.length}`
      : left
        ? String(left)
        : undefined,
    dis: !xs.length && !!left,
  }
}
const stages = computed<Stage[]>(() => {
  const x = v.value
  if (!x) return []
  return [
    {
      id: 'setup',
      label: 'Set up',
      state: x.need ? 'todo' : 'done',
    },
    ...(had.value.auto
      ? [
          dlStage('auto', 'Automatic'),
        ]
      : []),
    ...(had.value.manual
      ? [
          dlStage('manual', 'Manual'),
        ]
      : []),
    {
      id: 'install',
      label: 'Install',
      state: !x.left
        ? 'done'
        : x.running ? 'run' : 'todo',
      n: x.ready
        ? `${x.ready} ready`
        : undefined,
    },
  ]
})
const at = computed(() => Math.max(0, stages.value.findIndex((s) => s.id === stage.value)))
/* when the downloads start, their stage opens */
watch(() => !!v.value?.run, (r, was) => {
  if (r && !was && stage.value === 'setup') stage.value = stages.value.find((s) => s.id === 'auto' || s.id === 'manual')?.id ?? 'install'
})
const run = computed(() => {
  const r = v.value?.run
  const id = stage.value
  if (!r || (id !== 'auto' && id !== 'manual')) return null
  const items = part.value[id]
  const done = items.filter(settled).length
  return {
    title: id === 'auto'
      ? 'Automatic downloads'
      : 'Manual downloads',
    all: done === items.length,
    skipped: items.filter((x) => x.st === 'skipped').length,
    done,
    total: items.length,
    right: id === 'auto'
      ? 'From Nexus, with Premium'
      : 'You open each page, the file is picked up',
    items,
  }
})
const canGo = computed(() => !!v.value && (stage.value === 'setup'
  ? !v.value.need
  : stage.value === 'install'
    ? !v.value.running
    : true))
function next(): void {
  const x = v.value
  if (!x) return
  const nxt = stages.value[at.value + 1]
  if (stage.value === 'setup' && x.get && !x.run) {
    act('wizGetMods')
    return
  }
  if (nxt) {
    stage.value = nxt.id
    return
  }
  if (!x.left) act('wizNext')
  else act('mlInstall')
}
function back(): void {
  const prev = stages.value[at.value - 1]
  if (prev) stage.value = prev.id
  else act('wizBack')
}
/* TTW on for the profile Setup builds (not the app's active one) */
function enableTtw(): void {
  const p = G.wizTargetOf(G.S.wiz)
  if (p && typeof p === 'object') Object.assign(p, { ttwOn: true })
  tried.value = false
  G.commit()
}
/* TTW is not installed: back to the TTW step of Setup */
function toTtw(): void {
  G.S.wiz.step = 4
  G.commit()
}
function typed(value: string | undefined): void {
  key.value = value ?? ''
  inp('nxKey', key.value)
}
</script>

<template>
  <UiPanel v-if="v">
    <UiStepper :steps="stages.map((x) => x.label)" :cur="at" label="Getting the mods" @go="stage = stages[$event]?.id ?? stage" />
    <template v-if="stage === 'setup'">
    <UiRows>
      <UiRow :parts="{ lead: '24px', acts: '330px' }" name="Nexus Mods" :sub="v.hasKey ? `${v.plan} · ${v.plan === 'Premium' ? 'downloads by itself' : 'you download, the file is picked up'}` : 'A Premium key downloads every mod by itself'">
        <template #lead><UiStatus :kind="v.plan === 'Premium' ? 'ok' : v.hasKey ? 'wait' : 'off'" /></template>
        <template #acts>
          <UiField v-if="!v.hasKey || v.replacing" id="wnxkey" compact :model-value="key" label="Paste your Nexus key" type="password" icon="key" @update:model-value="typed" />
          <UiButton v-if="v.hasKey && v.replacing" kind="ghost" sm label="Cancel" @click="act('nxReplace', 'no')" />
          <UiButton v-else-if="v.hasKey" kind="ghost" sm label="Change key" @click="act('nxReplace', 'yes')" />
        </template>
      </UiRow>
    </UiRows>
    <UiNotice
      v-if="v.need" :kind="tried ? 'err' : 'warn'" inline icon="ttw"
      :text="tried ? `Required: ${v.L.name} needs Tale of Two Wastelands.` : `${v.L.name} requires Tale of Two Wastelands.`"
    >
      <template #action>
        <UiButton v-if="v.ttwIn" kind="sec" label="Enable TTW" @click="enableTtw" />
        <UiButton v-else kind="sec" icon="back" label="Install TTW" @click="toTtw" />
      </template>
    </UiNotice>
    <UiRows>
      <UiRow v-if="v.auto" :parts="PARTS" name="Automatic" sub="From Nexus, with Premium" :meta="[String(v.auto)]">
        <template #lead><UiStatus kind="dl" /></template>
        <template #meta1><UiStatus kind="ok" label="Automatic" /></template>
      </UiRow>
      <UiRow
        v-if="v.hand" :parts="PARTS" name="Manual" :meta="[String(v.hand)]"
        :sub="v.auto ? 'Other sites: you open the page, the file is picked up' : 'You open each page, the file is picked up'"
      >
        <template #lead><UiStatus kind="hand" /></template>
        <template #meta1><UiStatus kind="warn" label="Needs you" /></template>
      </UiRow>
      <UiRow v-if="!v.auto && !v.hand" :parts="PARTS" name="Nothing to download" sub="Every mod is here already" :meta="['0']">
        <template #lead><UiStatus kind="ok" /></template>
        <template #meta1><UiStatus kind="ok" label="Done" /></template>
      </UiRow>
    </UiRows>
    </template>
    <template v-else-if="stage === 'install'">
      <UiRows>
        <UiRow :parts="PARTS" name="Installed" sub="In the profile already" :meta="[String(v.c.present)]">
          <template #lead><UiStatus kind="ok" /></template>
          <template #meta1><UiStatus kind="ok" label="Done" /></template>
        </UiRow>
        <UiRow v-if="v.c.asks" :parts="PARTS" name="Waiting for your answers" sub="Install options to choose" :meta="[String(v.c.asks)]">
          <template #lead><UiStatus kind="warn" /></template>
          <template #meta1><UiButton kind="sec" sm label="Answer…" @click="act('mlAsk')" /></template>
        </UiRow>
        <UiRow :parts="PARTS" name="Ready to install" sub="Downloaded, installs on Next" :meta="[String(v.ready)]">
          <template #lead><UiStatus kind="ready" /></template>
          <template #meta1><UiStatus :kind="v.running ? 'run' : v.ready ? 'wait' : 'ok'" :label="v.running ? 'Installing' : v.ready ? 'Waiting' : 'None'" /></template>
        </UiRow>
      </UiRows>
      <UiTimeBar
        :segs="[['ok', v.c.present], ['ready', v.ready]]" :total="Math.max(1, v.c.all - v.c.off)"
        :left="`${v.c.present} of ${v.c.all - v.c.off} installed`" :centre="`${Math.round(100 * v.c.present / Math.max(1, v.c.all - v.c.off))} %`"
        :right="v.running ? 'Installing…' : v.left ? `${v.left} to go` : 'All in'"
      />
    </template>
    <UiNotice
      v-else-if="!run" kind="info" inline icon="info"
      :text="stages[at]?.state === 'done' ? 'All of these are in.' : 'These download once Set up is done: press Next there.'"
    />
    <UiDownloadRun
      v-else v-bind="run" @open="act('mdwOpenPage', $event)" @choose="act('mdwChoose', $event)"
      @skip="act('mdwSkip', $event)" @stop="act('wizGetStop')"
    />
  </UiPanel>
  <UiPanel v-else>
    <UiNotice kind="info" inline icon="archive" text="No collection yet. Import one, or skip and add mods later." />
  </UiPanel>
  <UiWizNav>
    <template #back><UiButton kind="ghost" icon="back" label="Back" @click="back" /></template>
    <UiButton v-if="!v || v.left" kind="ghost" label="Skip" @click="act('wizModsLater')" />
    <UiButton v-if="!v" kind="sec" icon="plus" label="Import a collection…" @click="act('wizImport')" />
    <UiNextButton
      v-else :ready="canGo" :busy="v.running" :label="v.running ? 'Installing' : stage === 'install' && v.left ? 'Install' : 'Next'"
      @next="next" @blocked="tried = true"
    />
  </UiWizNav>
</template>

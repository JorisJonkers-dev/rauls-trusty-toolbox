<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Setup, Mods: getting the mods of the chosen profile, in the card every step uses. The work has four stages, shown as a
     stepper at the top of the card: Overview (the Nexus account, TTW, and which mods come by
     themselves and which by hand), Automatic downloads (Nexus Premium), Manual downloads (pages the person opens),
     Install. The stages have their own Back and Next at the bottom of the card; Next on Overview starts the downloads,
     and Install has its action there. The Setup buttons under the card stay apart: Back, Skip, and a Next that is greyed
     out until every mod is in. -->
<script setup lang="ts">
import type { RowParts } from '../ui'
import { computed, ref, watch } from 'vue'
import { act, G, tick } from '../bridge'
import NexusRow from '../parts/NexusRow.vue'
import {
  UiButton,
  UiDownloadRun,
  UiNextButton,
  UiNotice,
  UiPanel,
  UiRow,
  UiRows,
  UiStageNav,
  UiStatus,
  UiStepper,
  UiTimeBar,
  UiWizNav,
} from '../ui'

type StageId = 'overview' | 'auto' | 'manual' | 'install'
const IDS: StageId[] = [
  'overview',
  'auto',
  'manual',
  'install',
]
const NAMES = [
  'Overview',
  'Automatic downloads',
  'Manual downloads',
  'Install',
]
const PARTS: RowParts = {
  lead: '24px',
  meta: ['56px', '130px'],
}
const tried = ref(false)
const stage = ref<StageId>('overview')
const v = computed(() => {
  tick()
  const W = G.S.wiz
  const L = G.wizListOf(W)
  if (!L) return null
  const p = G.wizTargetOf(W)
  const c = G.mlCounts(L, p)
  const prem = G.nxPremium()
  const others = G.mdwIds(L, 'rest').length
  const missing = G.mdwIds(L, 'nokey').length
  const inst = G.mlRun()
  const run = G.wizGetModel(L)
  const items = run?.items ?? []
  return {
    L,
    c,
    prem,
    /* still to download: from Nexus, and from other sites */
    nexus: missing - others,
    others,
    get: missing,
    all: c.all - c.off,
    ready: c.ready - c.failed - c.asks,
    left: G.wizModsLeft(),
    need: G.mlNeedsTtw(L, p),
    ttwIn: !!G.S.g.ttwInstalled,
    installing: !!inst && inst.list === L.id && inst.state === 'running',
    run: !!run,
    auto: items.filter((x) => x.auto),
    manual: items.filter((x) => !x.auto),
  }
})
const at = computed(() => IDS.indexOf(stage.value))
const summary = computed(() => {
  const x = v.value
  return x
    ? `${x.c.present} of ${x.all} installed${x.ready
      ? ` · ${x.ready} ready to install`
      : ''}`
    : ''
})
/* Automatic has nothing to do without Premium: Back and Next pass it, the stepper still opens it */
const noAuto = computed(() => !!v.value && !v.value.auto.length && !(v.value.prem && v.value.nexus))
/* once the downloads run, or when there is nothing to download, every stage can be opened */
const reach = computed(() => v.value && (v.value.run || !v.value.get)
  ? 3
  : 0)
function step(d: 1 | -1): StageId | undefined {
  const to = IDS[at.value + d]
  return to === 'auto' && noAuto.value
    ? IDS[at.value + 2 * d]
    : to
}
const prev = computed(() => step(-1))
const next = computed(() => step(1))
/* when the downloads start, the first stage with work opens */
watch(() => !!v.value?.run, (r, was) => {
  if (r && !was && stage.value === 'overview') stage.value = v.value?.auto.length ? 'auto' : 'manual'
})
const items = computed(() => stage.value === 'auto'
  ? (v.value?.auto ?? [])
  : (v.value?.manual ?? []))
/* Next of a stage: from Overview it starts the downloads, which opens their stage; otherwise the next stage */
function onward(): void {
  const x = v.value
  if (stage.value === 'overview' && x?.get && !x.run) act('wizGetMods')
  else if (next.value) stage.value = next.value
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
</script>

<template>
  <UiPanel v-if="v">
    <UiStepper
      :steps="NAMES" :cur="at" :skipped="noAuto ? [1] : []" :reach="reach"
      label="Stages of getting the mods" @go="stage = IDS[$event] ?? stage"
    />
    <template v-if="stage === 'overview'">
      <UiRows><NexusRow /></UiRows>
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
        <UiRow
          :parts="PARTS" name="From Nexus Mods" :meta="[String(v.nexus)]"
          :sub="v.prem ? 'Download by themselves, with your Premium account' : 'By hand without Premium: you open each mod page'"
        >
          <template #lead><UiStatus :kind="v.prem ? 'dl' : 'hand'" /></template>
          <template #meta1>
            <UiStatus v-if="!v.nexus" kind="ok" label="Done" />
            <UiStatus v-else-if="v.prem" kind="ok" label="Automatic" />
            <UiStatus v-else kind="hand" label="Manual" />
          </template>
        </UiRow>
        <UiRow :parts="PARTS" name="From other sites" sub="By hand: you open each page, the file is picked up" :meta="[String(v.others)]">
          <template #lead><UiStatus kind="hand" /></template>
          <template #meta1>
            <UiStatus v-if="!v.others" kind="ok" label="Done" />
            <UiStatus v-else kind="hand" label="Manual" />
          </template>
        </UiRow>
      </UiRows>
    </template>
    <template v-else-if="stage === 'install'">
      <UiRows>
        <UiRow v-if="v.c.asks" :parts="PARTS" name="Waiting for your answers" sub="Install options to choose" :meta="[String(v.c.asks)]">
          <template #lead><UiStatus kind="warn" /></template>
          <template #meta1><UiButton kind="sec" sm label="Answer…" @click="act('mlAsk')" /></template>
        </UiRow>
        <UiRow :parts="PARTS" name="Ready to install" sub="Downloaded, not in the profile yet" :meta="[String(v.ready)]">
          <template #lead><UiStatus kind="ready" /></template>
          <template #meta1>
            <UiStatus :kind="v.installing ? 'run' : v.ready ? 'wait' : 'ok'" :label="v.installing ? 'Installing' : v.ready ? 'Waiting' : 'None'" />
          </template>
        </UiRow>
        <UiRow :parts="PARTS" name="Still to download" sub="Not here yet: see the two download stages" :meta="[String(v.get)]">
          <template #lead><UiStatus kind="dl" /></template>
          <template #meta1><UiStatus :kind="v.get ? 'wait' : 'ok'" :label="v.get ? 'Not yet' : 'None'" /></template>
        </UiRow>
      </UiRows>
      <UiTimeBar
        :segs="[['ok', v.c.present], ['ready', v.ready]]" :total="Math.max(1, v.all)"
        :left="`${v.c.present} of ${v.all} installed`" :centre="`${Math.round(100 * v.c.present / Math.max(1, v.all))} %`"
        :right="v.installing ? 'Installing…' : v.left ? `${v.left} to go` : 'All in'"
      />
    </template>
    <UiDownloadRun
      v-else-if="items.length" :items="items"
      :note="stage === 'auto' ? 'Nexus Premium, by itself' : 'You open each page, the file is picked up'"
      @open="act('mdwOpenPage', $event)" @choose="act('mdwChoose', $event)" @skip="act('mdwSkip', $event)"
    />
    <UiNotice
      v-else-if="stage === 'auto' && noAuto" kind="info" inline icon="info"
      text="Needs a Nexus Premium account. Without one every mod is a manual download."
    />
    <UiNotice v-else-if="v.run || !v.get" kind="ok" inline icon="ok" text="Nothing left to download here." />
    <UiNotice v-else kind="info" inline icon="info" text="The downloads are not running.">
      <template #action><UiButton kind="sec" icon="dl" label="Download" @click="act('wizGetMods')" /></template>
    </UiNotice>
    <UiStageNav label="Stages of getting the mods">
      <template v-if="prev" #back><UiButton kind="ghost" icon="back" label="Back" @click="stage = prev" /></template>
      <template #note><template v-if="stage === 'overview'">{{ summary }}</template></template>
      <UiButton v-if="items.length && (stage === 'auto' || stage === 'manual')" kind="ghost" label="Pause" @click="act('wizGetStop')" />
      <template v-if="stage === 'install'">
        <UiStatus v-if="!v.left" kind="ok" label="All in" />
        <UiButton v-else-if="v.installing" kind="primary" busy label="Installing" />
        <UiButton v-else-if="v.ready" kind="primary" icon="dl" :label="`Install ${v.ready} mods`" @click="act('mlInstall')" />
        <UiStatus v-else kind="wait" label="Nothing to install yet" />
      </template>
      <UiNextButton v-else :ready="stage !== 'overview' || !v.need" @next="onward" @blocked="tried = true" />
    </UiStageNav>
  </UiPanel>
  <UiPanel v-else>
    <UiNotice kind="info" inline icon="archive" text="No collection yet. Import one, or skip and add mods later." />
  </UiPanel>
  <UiWizNav>
    <template #back><UiButton kind="ghost" icon="back" label="Back" @click="act('wizBack')" /></template>
    <UiButton v-if="!v || v.left" kind="ghost" label="Skip" @click="act('wizModsLater')" />
    <UiButton v-if="!v" kind="sec" icon="plus" label="Import a collection…" @click="act('wizImport')" />
    <UiButton
      v-else kind="primary" label="Next" trail="chev" :dis="!!v.left"
      :title="v.left ? 'Install the mods first, or press Skip' : undefined" @click="act('wizNext')"
    />
  </UiWizNav>
</template>

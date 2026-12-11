<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Setup, Mods: getting the mods of the chosen profile, in the card every step uses. Nexus Mods (the key that makes
     downloads automatic), what TTW the list requires, then one boxed row per kind of mod (installed, automatic, manual,
     waiting for answers, ready to install) with its count and status at the end, and the bar of the whole list. While the mods are being got, the run (UiDownloadRun) takes their place and Next shows it is busy. Next does
     the work left (gets the mods, then installs them) and goes on when every mod is in; Skip goes on without them. -->
<script setup lang="ts">
import type { RowParts } from '../ui'
import { computed, ref } from 'vue'
import { act, G, inp, tick } from '../bridge'
import { UiButton, UiDownloadRun, UiField, UiNextButton, UiNotice, UiPanel, UiRow, UiRows, UiStatus, UiTimeBar, UiWizNav } from '../ui'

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
    plan: n.check === 'premium'
      ? 'Premium'
      : n.check === 'free'
        ? 'Free'
        : n.check ? 'Not checked' : 'Key saved',
    run: G.wizGetModel(L),
  }
})
const canGo = computed(() => !!v.value && !v.value.need && !v.value.running)
function next(): void {
  const x = v.value
  if (!x || !x.left) {
    act('wizNext')
    return
  }
  if (x.get) act('wizGetMods')
  else act('mlInstall')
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
    <UiRows>
      <UiRow :parts="{ lead: '24px', acts: '260px' }" name="Nexus Mods" :sub="v.hasKey ? `${v.plan} · ${v.plan === 'Premium' ? 'downloads by itself' : 'you download, the file is picked up'}` : 'A Premium key downloads every mod by itself'">
        <template #lead><UiStatus :kind="v.plan === 'Premium' ? 'ok' : v.hasKey ? 'wait' : 'off'" /></template>
        <template #acts>
          <UiField v-if="!v.hasKey" id="wnxkey" compact :model-value="key" label="Paste your Nexus key" type="password" icon="key" @update:model-value="typed" />
          <UiButton v-else kind="ghost" sm label="Change key" @click="act('nxReplace', 'yes')" />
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
    <template v-if="!v.run">
    <UiRows>
      <UiRow :parts="PARTS" name="Installed" sub="In the profile already" :meta="[String(v.c.present)]">
        <template #lead><UiStatus kind="ok" /></template>
        <template #meta1><UiStatus kind="ok" label="Done" /></template>
      </UiRow>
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
      <UiRow v-if="v.c.asks" :parts="PARTS" name="Waiting for your answers" sub="Install options to choose" :meta="[String(v.c.asks)]">
        <template #lead><UiStatus kind="warn" /></template>
        <template #meta1><UiButton kind="sec" sm label="Answer…" @click="act('mlAsk')" /></template>
      </UiRow>
      <UiRow :parts="PARTS" name="Ready to install" sub="Downloaded, waiting to go in" :meta="[String(v.ready)]">
        <template #lead><UiStatus kind="ready" /></template>
        <template #meta1><UiStatus :kind="v.ready ? 'wait' : 'ok'" :label="v.ready ? 'Waiting' : 'None'" /></template>
      </UiRow>
    </UiRows>
    <UiTimeBar
      :segs="[['ok', v.c.present], ['ready', v.ready], ['hand', v.hand]]" :total="Math.max(1, v.c.all - v.c.off)"
      :left="`${v.c.present} of ${v.c.all - v.c.off} installed`" :centre="`${Math.round(100 * v.c.present / Math.max(1, v.c.all - v.c.off))} %`"
      :right="v.running ? 'Installing…' : v.left ? `${v.left} to go` : 'All in'"
    />
    </template>
    <UiDownloadRun
      v-if="v.run" v-bind="v.run" @open="act('mdwOpenPage', $event)" @choose="act('mdwChoose', $event)"
      @skip="act('mdwSkip', $event)" @stop="act('wizGetStop')"
    />
  </UiPanel>
  <UiPanel v-else>
    <UiNotice kind="info" inline icon="archive" text="No collection yet. Import one, or skip and add mods later." />
  </UiPanel>
  <UiWizNav>
    <template #back><UiButton kind="ghost" icon="back" label="Back" @click="act('wizBack')" /></template>
    <UiButton v-if="!v || v.left" kind="ghost" label="Skip" @click="act('wizModsLater')" />
    <UiButton v-if="!v" kind="sec" icon="plus" label="Import a collection…" @click="act('wizImport')" />
    <UiNextButton
      v-else :ready="canGo" :busy="v.running || (!!v.run && !v.run.all)" :label="v.running ? 'Installing' : v.run && !v.run.all ? 'Getting mods' : 'Next'"
      @next="next" @blocked="tried = true"
    />
  </UiWizNav>
</template>

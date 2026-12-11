<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Setup, TTW (optional): the Fallout 3 folder and the TTW installer file, each the shared folder block with its search
     bar, both looked for by themselves when the step opens. Skip goes on without TTW; Next installs TTW (the bar under
     the card) and goes on when it is in. Next pressed while something is missing turns red and shakes. -->
<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { act, G, tick } from '../bridge'
import { STEP_ROW, UiButton, UiFindBar, UiFolder, UiNotice, UiPanel, UiRow, UiRows, UiStatus, UiStepNav, UiStepProgress } from '../ui'
import { jobP, useAutoStart } from './job'
import { useRequired } from './required'

const GB = 25
const FO3 = [
  'Steam library · C:\\Program Files (x86)\\Steam',
  'Steam library · D:\\SteamLibrary',
  'GOG Galaxy · C:\\GOG Games',
  'other folders on C:, D: and E:',
]
const FILE = [
  'Downloads',
  'Desktop',
  'Documents',
  'the storage folder',
]
const STEPS = [
  'Checking the Fallout 3 files',
  'Converting sound',
  'Building archives',
  'Patching plugins',
]
const last = ref(0)
const v = computed(() => {
  tick()
  const W = G.S.wiz
  const fo3 = W.fo3 ?? null
  const ttwF = jobP('find:ttwfile')
  const fileOk = G.UT.found || !G.S.g.scen.ttwFile
  const free = W.store?.free ?? 0
  return {
    fo3,
    fo3P: jobP('find:wfo3'),
    fo3Ok: !!fo3?.ok,
    fileP: ttwF,
    fileOk,
    filePath: fileOk
      ? (G.UT.path || `C:\\Users\\Player\\Downloads\\${G.S.g.ttwFile ?? 'TTW_3.4.0.exe'}`)
      : '',
    room: free >= GB,
    free,
    p: jobP('wttw'),
    added: W.ttw === 'added',
  }
})
watch(() => v.value.p, (p) => {
  if (p !== null) last.value = p
})
/* both are looked for by themselves when the step opens */
useAutoStart(() => !v.value.fo3 && v.value.fo3P === null, () => act('findFolder', 'wfo3'))
useAutoStart(() => !v.value.fileOk && v.value.fileP === null && !G.UT.watch, () => act('ttwFind'))
const ready = computed(() => v.value.fo3Ok && v.value.fileOk && v.value.room)
/* Next waits for TTW, or Skip goes on without it; pressed early it marks what is missing, or points at Install */
const { blocked, press } = useRequired(() => v.value.added)
const pct = computed(() => v.value.added
  ? 100
  : Math.round((v.value.p ?? last.value) * 100))
const step = computed(() => Math.min(3, Math.floor((v.value.p ?? last.value) * 4)))
function install(): void {
  if (ready.value) act('wizTtw', 'add')
  else press()
}
function skip(): void {
  act('wizTtw', 'skip')
  act('wizNext')
}
function typedFo3(path: string): void {
  const known = (G.FOLDERS.fo3 ?? []).find(([, p]) => p.toLowerCase() === path.toLowerCase())
  G.S.wiz.fo3 = path
    ? { path, ok: !!known?.[2] }
    : null
  G.commit()
}
function opened(path: string): void {
  G.toast(`Opened ${path} in the file manager`)
  G.commit()
}
</script>

<template>
  <UiPanel>
    <UiFolder
      id="wfo3" label="Fallout 3 · Game of the Year Edition, any drive" :path="v.fo3?.path ?? ''"
      :state="v.fo3P !== null ? 'run' : v.fo3Ok ? 'ok' : v.fo3 ? 'err' : 'off'" find
      @commit="typedFo3" @browse="act('pickFolder', 'wfo3')" @find="act('findFolder', 'wfo3')" @open="opened(v.fo3?.path ?? '')"
    >
      <UiFindBar
        :p="v.fo3P" :places="FO3" :ok="v.fo3Ok ? 'Found Fallout 3 in your Steam library' : null"
        :fail="blocked ? 'Required for TTW. Browse for the Fallout 3 folder.' : 'Not found. Browse for the Fallout 3 folder.'"
      />
    </UiFolder>
    <UiFolder
      id="wttwfile" label="TTW installer · from the TTW site, free" :path="v.filePath"
      :state="v.fileP !== null ? 'run' : v.fileOk ? 'ok' : 'err'" find fixed
      @find="act('ttwFind')" @open="opened(v.filePath)"
    >
      <template #extra><UiButton kind="ghost" sm icon="folder" title="Browse for the file" @click="act('pickFolder', 'ttwfile')" /></template>
      <UiFindBar
        :p="v.fileP" :places="FILE" :ok="v.fileOk ? 'Found the TTW installer in Downloads' : null"
        :fail="G.UT.watch ? 'Watching Downloads for the file…' : blocked ? 'Required for TTW. Download it from the TTW site.' : 'Not found. Download it from the TTW site.'"
      />
    </UiFolder>
    <UiRows>
      <UiRow :parts="STEP_ROW" :name="`Tale of Two Wastelands ${G.S.g.ttwVer ?? '3.4.0'}`" sub="Fallout 3 inside New Vegas · about 25 GB">
        <template #lead><UiStatus :kind="v.added ? 'ok' : v.p !== null ? 'run' : 'wait'" /></template>
        <template #meta0>
          <UiStatus v-if="v.added" kind="ok" label="Installed" />
          <UiStatus v-else-if="v.p !== null" kind="run" label="Installing" />
          <UiStatus v-else kind="wait" label="Not installed" />
        </template>
        <template #acts>
          <UiButton
            v-if="!v.added && v.p === null" kind="primary" sm verb="install" label="Install" :nudge="blocked && ready"
            @click="install"
          />
        </template>
      </UiRow>
    </UiRows>
    <UiStepProgress v-if="v.p !== null || v.added" :pct="pct" :stages="STEPS" :stage="step" :done="v.added" />
    <UiNotice v-if="!v.room" kind="warn" inline :text="`Not enough space for TTW: it needs ${GB} GB and the storage folder has ${v.free} GB free.`" />
  </UiPanel>
  <UiStepNav
    :ready="v.added" :hold="v.p !== null ? true : undefined" hold-title="TTW is installing" :skip="!v.added && v.p === null"
    @back="act('wizBack')" @skip="skip" @next="act('wizNext')" @blocked="press"
  />
</template>

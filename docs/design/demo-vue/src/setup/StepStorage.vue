<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Setup, Storage: where mods, LOD and backups live. One question and the shared folder block. -->
<script setup lang="ts">
import { computed } from 'vue'
import { act, G, tick } from '../bridge'
import { UiButton, UiFolder, UiNotice, UiQuestion, UiWizNav } from '../ui'

const NEED = 30
const store = computed(() => {
  tick()
  return G.S.wiz.store ?? null
})
const low = computed(() => !!store.value && store.value.free < 20)
/* a typed path: the free room comes from the drive it is on (the demo knows three drives) */
function typed(path: string): void {
  if (!path) {
    G.S.wiz.store = null
  } else {
    const drive = path.slice(0, 2).toUpperCase()
    const known = (G.FOLDERS.store ?? []).find(([, p]) => p.slice(0, 2).toUpperCase() === drive)
    G.S.wiz.store = { path, free: known?.[3] ?? 142 }
  }
  G.commit()
}
/* the app opens the folder in the file manager; the demo says so */
function opened(): void {
  G.toast(`Opened ${store.value?.path ?? ''} in the file manager`)
  G.commit()
}
</script>

<template>
  <UiQuestion icon="box" q="Where should mods live?" sub="Mods, LOD and backups. Never the game folder. About 30 GB." />
  <UiFolder
    id="wstore" label="Storage folder" :path="store?.path ?? ''" :state="store ? 'ok' : 'off'"
    :why="store ? undefined : 'Type a folder, or Browse for one.'" :space="store ? { free: store.free, need: NEED } : undefined"
    @commit="typed" @browse="act('pickFolder', 'wstore')" @open="opened"
  />
  <UiNotice v-if="low" kind="warn" inline text="Low on space. TTW and a High LOD may not fit." />
  <UiWizNav :why="store ? undefined : 'Pick a storage folder'">
    <template #back><UiButton kind="ghost" icon="back" label="Back" @click="act('wizBack')" /></template>
    <UiButton kind="primary" label="Next" :dis="!store" @click="act('wizNext')" />
  </UiWizNav>
</template>

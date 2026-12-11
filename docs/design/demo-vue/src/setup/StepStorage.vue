<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Setup, Storage: where mods, LOD and backups live. One question and the shared folder block, in the step's card. Next pressed with no folder marks it Required. -->
<script setup lang="ts">
import { computed, ref } from 'vue'
import { act, G, tick } from '../bridge'
import { UiButton, UiFolder, UiNextButton, UiNotice, UiPanel, UiWizNav } from '../ui'

const NEED = 30
const store = computed(() => {
  tick()
  return G.S.wiz.store ?? null
})
const tried = ref(false)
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
  <UiPanel>
    <UiFolder
      id="wstore" label="Storage folder · Mods, LOD and backups, never the game folder" :path="store?.path ?? ''"
      :state="store ? 'ok' : tried ? 'err' : 'off'" :why="store ? undefined : tried ? 'Required' : 'Type a folder, or Browse for one.'"
      :space="store ? { free: store.free, need: NEED } : undefined"
      @commit="typed" @browse="act('pickFolder', 'wstore')" @open="opened"
    />
    <UiNotice v-if="low" kind="warn" inline text="Low on space. TTW and a High LOD may not fit." />
  </UiPanel>
  <UiWizNav>
    <template #back><UiButton kind="ghost" icon="back" label="Back" @click="act('wizBack')" /></template>
    <UiNextButton :ready="!!store" @next="act('wizNext')" @blocked="tried = true" />
  </UiWizNav>
</template>

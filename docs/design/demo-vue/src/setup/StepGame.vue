<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Setup, Game: where Fallout: New Vegas is. The shared folder block; under the field a search bar that looks for the
     game by itself when the step opens and names each place it looks, then says where it found the game (green) or that
     it did not (red, with Browse). A typed or browsed folder is checked the same way. -->
<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { act, G, tick } from '../bridge'
import { UiButton, UiFindBar, UiFolder, UiWizNav } from '../ui'

/* the places the search goes through, in order */
const PLACES = [
  'Steam library · C:\\Program Files (x86)\\Steam',
  'Steam library · D:\\SteamLibrary',
  'GOG Galaxy · C:\\GOG Games',
  'Epic Games · C:\\Program Files\\Epic Games',
  'other folders on C:, D: and E:',
]
const tried = ref(false)
const shake = ref(false)
const v = computed(() => {
  tick()
  const j = G.J['find:wfnv']
  const p = typeof j === 'object' && j !== null && 'p' in j && typeof j.p === 'number'
    ? j.p
    : null
  const game = G.S.wiz.game ?? null
  const ok = !!game?.ok
  const path = game?.path ?? ''
  return {
    p,
    ok,
    path,
    game,
    state: p !== null
      ? 'run' as const
      : ok
        ? 'ok' as const
        : game ? 'err' as const : 'off' as const,
    where: path.includes('SteamLibrary') || path.includes('Steam')
      ? 'your Steam library'
      : path.includes('GOG')
        ? 'GOG Galaxy'
        : 'that folder',
  }
})
/* looks by itself when the step opens with no game picked and no search running */
watch(() => !v.value.game && v.value.p === null, (idle) => {
  if (idle) act('findFolder', 'wfnv')
}, { immediate: true })
const blocked = computed(() => tried.value && !v.value.ok)
function typed(path: string): void {
  const known = (G.FOLDERS.fnv ?? []).find(([, p]) => p.toLowerCase() === path.toLowerCase())
  G.S.wiz.game = path
    ? { path, ok: !!known?.[2] }
    : null
  G.commit()
}
function opened(): void {
  G.toast(`Opened ${v.value.path} in the file manager`)
  G.commit()
}
function next(): void {
  if (v.value.ok) {
    act('wizNext')
    return
  }
  tried.value = true
  shake.value = false
  requestAnimationFrame(() => (shake.value = true))
}
</script>

<template>
  <UiFolder
    id="wfnv" label="Fallout: New Vegas · Steam or GOG, any drive" :path="v.path" :state="v.state" find
    @commit="typed" @browse="act('pickFolder', 'wfnv')" @find="act('findFolder', 'wfnv')" @open="opened"
  >
    <UiFindBar
      :p="v.p" :places="PLACES" :ok="v.ok ? `Found Fallout: New Vegas in ${v.where}` : null"
      :fail="v.path ? 'No FalloutNV.exe in that folder. Pick the folder that holds it.' : 'Not found in Steam, GOG, Epic or on your drives. Browse for the folder.'"
    />
  </UiFolder>
  <UiWizNav>
    <template #back><UiButton kind="ghost" icon="back" label="Back" @click="act('wizBack')" /></template>
    <UiButton
      kind="primary" label="Next" :danger="blocked" :class="{ 'ui-shake': shake && blocked }"
      @click="next" @animationend="shake = false"
    />
  </UiWizNav>
</template>

<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Setup, Game: where Fallout: New Vegas is. The shared folder block: typed in, browsed for or found on the drives. -->
<script setup lang="ts">
import { computed } from 'vue'
import { act, G, tick } from '../bridge'
import { UiButton, UiFolder, UiQuestion, UiWizNav } from '../ui'

const v = computed(() => {
  tick()
  const W = G.S.wiz
  const looking = !!G.J['find:wfnv']
  const game = W.game ?? null
  const ok = !!game?.ok
  return {
    looking,
    ok,
    path: game?.path ?? '',
    state: looking
      ? 'run' as const
      : ok
        ? 'ok' as const
        : game ? 'err' as const : 'off' as const,
    why: looking
      ? 'Looking for copies on your drives…'
      : ok
        ? 'Found'
        : game
          ? (game.path ? 'That folder has no FalloutNV.exe. Pick the folder that holds it.' : 'Not found. Pick the folder that holds FalloutNV.exe.')
          : 'The folder that holds FalloutNV.exe, in your Steam or GOG library.',
  }
})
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
</script>

<template>
  <UiQuestion :icon="v.state === 'err' ? 'err' : 'game'" q="Where is Fallout: New Vegas?" :sub="v.ok ? '1.4.0.525 · all DLC found' : 'Steam or GOG, any drive.'" />
  <UiFolder
    id="wfnv" label="Fallout: New Vegas" :path="v.path" :state="v.state" :why="v.why" find
    @commit="typed" @browse="act('pickFolder', 'wfnv')" @find="act('findFolder', 'wfnv')" @open="opened"
  />
  <UiWizNav :why="!v.ok && !v.looking ? 'Pick the game folder' : undefined">
    <template #back><UiButton kind="ghost" icon="back" label="Back" @click="act('wizBack')" /></template>
    <UiButton kind="primary" label="Next" :dis="!v.ok || v.looking" @click="act('wizNext')" />
  </UiWizNav>
</template>

<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Setup, Profile: where the setup starts. Every option is the same card: the tested profiles, Empty, and three ways in
     from outside (a Mod Organizer 2 profile, a collection file, a mod list from Nexus Mods). Picking MO2 opens its
     import at once. Next pressed with nothing picked turns red and shakes. -->
<script setup lang="ts">
import type { PickCard } from '../ui'
import { computed, ref } from 'vue'
import { act, G, tick } from '../bridge'
import { UiButton, UiPanel, UiPickCards, UiWizNav } from '../ui'

const tried = ref(false)
const shake = ref(false)
const v = computed(() => {
  tick()
  const W = G.S.wiz
  const later = W.ttw !== 'added'
    ? ', install it later'
    : ''
  const seeds: PickCard[] = G.SEED.map((sd) => ({
    id: sd.id,
    icon: 'user',
    title: sd.name,
    text: sd.blurb,
    meta: sd.id === 'beaut'
      ? `${G.mlBeautiful().mods.filter((m) => m.on).length} mods enabled · requires TTW${later}`
      : `${sd.on.length} mods enabled${sd.ttw
        ? ` · uses TTW${later}`
        : ''}`,
    tag: 'Stable',
  }))
  const mo2 = W.mo2 ?? null
  const cards: PickCard[] = [
    ...seeds,
  ]
  const from: PickCard[] = [
    {
      id: 'mo2',
      icon: 'archive',
      title: 'MO2 import',
      text: mo2
        ? `${mo2.profile} · ${mo2.enabled} mods on`
        : 'A Mod Organizer 2 profile.',
    },
    {
      id: 'nexus',
      icon: 'dl',
      title: 'Nexus Mods',
      text: 'Take a mod list from Nexus.',
    },
    {
      id: 'mimport',
      icon: 'box',
      title: 'Collection',
      text: 'Import one someone shared.',
    },
    {
      id: 'empty',
      icon: 'plus',
      title: 'Empty',
      text: 'Every mod off. Build your own.',
    },
  ]
  return {
    cards,
    from,
    prof: W.prof ?? null,
    mo2,
  }
})
const blocked = computed(() => tried.value && !v.value.prof)
function pick(id: string): void {
  tried.value = false
  if (id === 'mo2' && !v.value.mo2) {
    act('mo2Open')
    return
  }
  act('wizProf', id)
}
function next(): void {
  if (v.value.prof) {
    act('wizNext')
    return
  }
  tried.value = true
  shake.value = false
  requestAnimationFrame(() => (shake.value = true))
}
</script>

<template>
  <UiPanel>
    <UiPickCards :model-value="v.prof" :cards="v.cards" :cols="3" label="Ready-made profiles" @pick="pick" />
    <UiPickCards :model-value="v.prof" :cards="v.from" :cols="4" label="Or start from" @pick="pick" />
  </UiPanel>
  <UiWizNav>
    <template #back><UiButton kind="ghost" icon="back" label="Back" @click="act('wizBack')" /></template>
    <UiButton
      kind="primary" label="Next" :danger="blocked" :class="{ 'ui-shake': shake && blocked }"
      @click="next" @animationend="shake = false"
    />
  </UiWizNav>
</template>

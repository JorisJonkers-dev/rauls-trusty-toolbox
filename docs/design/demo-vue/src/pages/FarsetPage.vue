<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- LOD settings, built only from the shared components: the fine-tune values the next build uses (Settings), and the
     advanced settings (Advanced). Done goes back to LOD; Restore defaults and Undo restore are in the ⋮ menu. -->
<script setup lang="ts">
import type { FarFine } from '../legacy'
import type { ActBtn } from '../parts/PageActs.vue'
import { computed } from 'vue'
import { act, G, inp, tick } from '../bridge'
import LodAdvanced from '../parts/LodAdvanced.vue'
import PageActs from '../parts/PageActs.vue'
import { UiPage, UiPageBar, UiSeg, UiSetRow, UiSetSection, UiSettings, UiSlider, UiSwitch } from '../ui'

const BASE: Record<string, FarFine> = {
  performance: {
    tex: 256,
    dist: 2,
    trees: 'sparse',
    plants: false,
  },
  balanced: {
    tex: 512,
    dist: 3,
    trees: 'normal',
    plants: false,
  },
  high: {
    tex: 1024,
    dist: 5,
    trees: 'dense',
    plants: true,
  },
}
const FALLBACK: FarFine = {
  tex: 512,
  dist: 3,
  trees: 'normal',
  plants: false,
}
const DIST = [
  '',
  'Near',
  'Short',
  'Normal',
  'Far',
  'Very far',
]
const NO_VALUE = ['', '', '', '', '', '']
const TEX: [string, string][] = [
  ['256', '256'],
  ['512', '512'],
  ['1024', '1024'],
]
const TREES: [string, string][] = [
  ['sparse', 'Sparse'],
  ['normal', 'Normal'],
  ['dense', 'Dense'],
]

const v = computed(() => {
  tick()
  const p = G.P()
  if (!p) return null
  const f = p.far.fine ?? BASE[p.far.q] ?? FALLBACK
  const buttons: ActBtn[] = [
    {
      label: 'Undo restore',
      kind: 'ghost',
      act: 'fineUndo',
      dis: !p.far.rp,
      title: 'Puts the settings back that the last Restore defaults changed.',
    },
    {
      label: 'Restore defaults',
      kind: 'ghost',
      act: 'fineReset',
      dis: G.lodRestorable(p).length === 0,
    },
    {
      label: 'Done',
      kind: 'primary',
      act: 'nav',
      arg: 'far',
    },
  ]
  return {
    tab: G.U.ptab?.farset ?? 'a',
    status: `${p.far.fine
      ? 'Custom'
      : G.QUAL[p.far.q]?.[0] ?? ''} · used by the next build`,
    buttons,
    tex: String(f.tex),
    dist: f.dist,
    distHelp: `How far LOD reaches · ${DIST[f.dist] ?? ''}`,
    trees: f.trees,
    plants: f.plants,
  }
})
</script>

<template>
  <UiPage v-if="v" id="farset">
    <template #bar>
      <UiPageBar
        icon="sliders" title="LOD settings" :status="v.status" :tab="v.tab" :tabs="[['a', 'Settings'], ['b', 'Advanced']]"
        @update:tab="act('ptab', `farset:${$event}`)"
      >
        <template #actions><PageActs :buttons="v.buttons" /></template>
      </UiPageBar>
    </template>

    <UiSettings v-if="v.tab === 'a'">
      <UiSetSection title="Fine-tune">
        <UiSetRow label="Texture size" help="Bigger looks sharper and uses more video memory.">
          <UiSeg :model-value="v.tex" :opts="TEX" label="Texture size" @update:model-value="act('fine', `tex:${$event}`)" />
        </UiSetRow>
        <UiSetRow label="Distance" :help="v.distHelp">
          <UiSlider
            :model-value="v.dist" :min="1" :max="5" :step="1" label="Distance" :names="NO_VALUE"
            @update:model-value="inp('fineDist', String($event))"
          />
        </UiSetRow>
        <UiSetRow label="Tree density" help="Trees and big shrubs in the distance.">
          <UiSeg :model-value="v.trees" :opts="TREES" label="Tree density" @update:model-value="act('fine', `trees:${$event}`)" />
        </UiSetRow>
        <UiSetRow label="Far desert plants" help="Small desert plants in the distance. Costs some frames.">
          <UiSwitch :model-value="v.plants" label="Far desert plants" @update:model-value="act('fine', `plants:${!v.plants}`)" />
        </UiSetRow>
      </UiSetSection>
    </UiSettings>
    <UiSettings v-else><LodAdvanced /></UiSettings>
  </UiPage>
</template>

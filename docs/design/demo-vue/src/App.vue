<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The app shell, built from the shared components: top bar, sidebar, the page, the bars along the bottom, the footer.
     Setup uses the same top bar, footer and action bar, with the stepper. A page in PAGES_VUE renders as a Vue component;
     the others still come from the legacy builders. The dialogs in DIALOGS, the menu and the toasts are Vue; the other dialogs still come from the legacy overlay. -->
<script setup lang="ts">
import type { Component } from 'vue'
import { computed } from 'vue'
import { G, tick } from './bridge'
import { DIALOGS } from './dialogs'
import PaletteDialog from './dialogs/PaletteDialog.vue'
import ZoomLayer from './dialogs/ZoomLayer.vue'
import { PAGES_VUE } from './pages'
import MenuLayer from './parts/MenuLayer.vue'
import ScenPanel from './parts/ScenPanel.vue'
import ToastLayer from './parts/ToastLayer.vue'
import { STEPS_VUE } from './setup'
import { changesBar, navGroups, playButton } from './shell'
import { UiActionBar, UiButton, UiFooter, UiHero, UiSetupLayout, UiSidebar, UiStepper, UiTipLayer, UiTopBar } from './ui'
import LegacyHtml from './ui/LegacyHtml.vue'

/* the open dialog, when Vue draws it; the legacy overlay draws the others */
const dialog = computed(() => {
  tick()
  const d = G.U.dlg
  return d
    ? DIALOGS[`${d.t}:${d.k}`] ?? DIALOGS[d.t] ?? null
    : null
})
/* the test situations panel (Ctrl+Shift+D) */
const scen = computed(() => {
  tick()
  return !!G.U.scen
})
const view = computed(() => {
  tick()
  const { S, U } = G
  if (U.quit) return { mode: 'quit' as const }
  if (!S.wiz.done) {
    const s = S.wiz.step
    const vue: Component | null = STEPS_VUE[s] ?? null
    const steps = G.wizSteps().filter(([, i]) => i > 0)
    return {
      mode: 'setup' as const,
      welcome: s === 0,
      mark: s === 0
        ? G.welcomeMark()
        : '',
      key: `wiz${s}`,
      steps: steps.map(([t]) => t),
      stepIds: steps.map(([, i]) => i),
      cur: steps.findIndex(([, i]) => i === s),
      vue,
      overlays: G.overlays({
        toasts: true,
        menu: true,
        zoom: true,
        scen: true,
        dlg: Object.keys(DIALOGS),
      }),
    }
  }
  const page: Component | null = PAGES_VUE[U.page] ?? null
  G.histTrack()
  const p = G.P()
  return {
    mode: 'app' as const,
    page,
    title: G.pageTitle(),
    key: U.page,
    profile: p?.name ?? '',
    canBack: G.HIST.back.length > 0,
    canFwd: G.HIST.fwd.length > 0,
    profileOpen: U.menu?.anchor === 'profMenu:top',
    play: playButton(),
    nav: navGroups(),
    cur: U.page,
    changes: changesBar(),
    overlays: G.overlays({
      toasts: true,
      menu: true,
      zoom: true,
      scen: true,
      dlg: Object.keys(DIALOGS),
    }),
  }
})
/* a finished Setup step from the stepper: back to it */
function goStep(i: number): void {
  const v = view.value
  const id = v.mode === 'setup'
    ? v.stepIds[i]
    : undefined
  if (id === undefined) return
  G.S.wiz.step = id
  G.commit()
}
</script>

<template>
  <UiTipLayer />
  <div v-if="view.mode === 'quit'" class="wiz ui-quit">
    <div class="inner">
      <h1>Raul’s Toolbox has closed</h1>
      <p class="lead">Your setup is saved.</p>
      <UiButton kind="primary" label="Open again" act="reopen" />
    </div>
  </div>
  <template v-else-if="view.mode === 'setup'">
    <UiTopBar setup />
    <main id="main" class="main wizm" aria-label="Setup">
      <UiSetupLayout :welcome="view.welcome" :page-key="view.key">
        <template v-if="!view.welcome" #stepper>
          <UiStepper :steps="view.steps" :cur="view.cur" @go="goStep" />
        </template>
        <UiHero
          v-if="view.welcome" title="Let's get New Vegas ready."
          lead="A few steps: find the game, install the engine, pick a starting setup. Nothing in your game folder changes."
          note="About 5 minutes, plus the LOD build if you want it now."
        >
          <template #mark><LegacyHtml :html="view.mark" /></template>
          <template #action><UiButton kind="primary" lg label="Start" trail="chev" act="wizNext" /></template>
        </UiHero>
        <component :is="view.vue" v-else-if="view.vue" />
      </UiSetupLayout>
    </main>
    <UiFooter />
    <LegacyHtml :html="view.overlays" />
    <component :is="dialog" v-if="dialog" />
    <PaletteDialog />
    <ZoomLayer />
    <ScenPanel v-if="scen" />
    <MenuLayer />
    <ToastLayer />
  </template>
  <template v-else>
    <UiTopBar
      :profile="view.profile" :can-back="view.canBack" :can-fwd="view.canFwd" :profile-open="view.profileOpen"
    >
      <template #play>
        <UiButton
          :kind="view.play.kind" :icon="view.play.icon" :label="view.play.label" :act="view.play.act"
          :busy="view.play.busy" :dis="view.play.dis" :title="view.play.title" k="play:"
        />
      </template>
    </UiTopBar>
    <UiSidebar :groups="view.nav" :cur="view.cur" />
    <main id="main" class="main" :aria-label="view.title">
      <div class="mscroll">
        <component :is="view.page" v-if="view.page" :key="view.key" />
      </div>
      <UiActionBar v-if="view.changes === 'game'" label="Unsaved settings" note="Unsaved settings" version class="gbar">
        <UiButton kind="ghost" label="Revert" act="gsDiscard" />
        <UiButton kind="primary" icon="check" label="Apply" act="gsSave" />
      </UiActionBar>
      <UiActionBar v-else-if="view.changes === 'profile'" label="Changes" note="Unsaved changes" version>
        <UiButton kind="ghost" label="Discard" act="vDiscard" />
        <UiButton kind="primary" label="View changes" act="vChanges" />
        <UiButton kind="ghost" icon="x" act="vbarX" title="Dismiss" />
      </UiActionBar>
    </main>
    <UiFooter />
    <LegacyHtml :html="view.overlays" />
    <component :is="dialog" v-if="dialog" />
    <PaletteDialog />
    <ZoomLayer />
    <ScenPanel v-if="scen" />
    <MenuLayer />
    <ToastLayer />
  </template>
</template>

<style>
/* the screen after the window closed */
.ui-quit .inner {
  text-align: center;
  padding-top: 160px;

  .lead {
    margin: 0 auto 18px;
  }
}
</style>

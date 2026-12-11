<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The app shell, built from the shared components: top bar, sidebar, the page, the bars along the bottom, the footer.
     Setup uses the same top bar, footer and action bar, with the stepper. A page in PAGES_VUE renders as a Vue component;
     the others still come from the legacy builders. Dialogs, menus and toasts still come from the legacy overlays. -->
<script setup lang="ts">
import type { Component } from 'vue'
import { computed } from 'vue'
import { G, tick } from './bridge'
import FolderPicker from './dialogs/FolderPicker.vue'
import { PAGES_VUE } from './pages'
import { STEPS_VUE } from './setup'
import { changesBar, navGroups, playButton } from './shell'
import { UiActionBar, UiButton, UiFooter, UiHero, UiSidebar, UiStepper, UiTipLayer, UiTopBar, UiWizNav } from './ui'
import LegacyHtml from './ui/LegacyHtml.vue'

const QUIT = '<div class="wiz"><div class="inner" style="text-align:center;padding-top:160px"><h1>Raul’s Toolbox has closed</h1><p class="lead" style="margin:0 auto 18px">Your setup is saved.</p><button type="button" class="btn primary" data-act="reopen" data-arg="" data-k="reopen:">Open again</button></div></div>'

const folderDlg = computed(() => {
  tick()
  return G.U.dlg?.t === 'folder'
})
const view = computed(() => {
  tick()
  const { S, U } = G
  if (U.quit) return { mode: 'quit' as const }
  if (!S.wiz.done) {
    G.ABAR = ''
    const s = S.wiz.step
    const vue: Component | null = STEPS_VUE[s] ?? null
    const body = vue
      ? ''
      : (G.WIZ[s] ?? (() => ''))()
    const steps = G.wizSteps().filter(([, i]) => i > 0)
    return {
      mode: 'setup' as const,
      welcome: s === 0,
      mark: s === 0
        ? G.welcomeMark()
        : '',
      body,
      key: `wiz${s}`,
      steps: steps.map(([t]) => t),
      stepIds: steps.map(([, i]) => i),
      cur: steps.findIndex(([, i]) => i === s),
      vue,
      abar: s === 0 || vue
        ? ''
        : G.ABAR,
      overlays: G.overlays(),
    }
  }
  const page: Component | null = PAGES_VUE[U.page] ?? null
  G.ABAR = ''
  G.SIDE = ''
  let pageHtml = ''
  if (!page) {
    const build = G.PAGES[U.page] ?? G.PAGES.home
    pageHtml = build
      ? build()
      : ''
    if (G.PROP()) {
      if (G.ABAR) pageHtml = pageHtml.replace('</div>', `${G.headActions(G.ABAR)}</div>`)
      G.ABAR = ''
    }
    pageHtml = G.pageBarApply(pageHtml)
  }
  G.histTrack()
  const p = G.P()
  return {
    mode: 'app' as const,
    page,
    pageHtml,
    title: G.pageTitle(),
    key: U.page,
    profile: p?.name ?? '',
    canBack: G.HIST.back.length > 0,
    canFwd: G.HIST.fwd.length > 0,
    profileOpen: U.menu?.anchor === 'profMenu:top',
    play: playButton(),
    nav: navGroups(),
    cur: U.page,
    side: G.SIDE,
    abar: G.ABAR,
    changes: changesBar(),
    overlays: G.overlays(),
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
  <LegacyHtml v-if="view.mode === 'quit'" :html="QUIT" />
  <template v-else-if="view.mode === 'setup'">
    <UiTopBar setup />
    <main id="main" class="main wizm" aria-label="Setup">
      <div class="wiz">
        <div class="inner">
          <UiStepper v-if="!view.welcome" :steps="view.steps" :cur="view.cur" @go="goStep" />
          <div :class="{ wizcard: !view.welcome }">
          <div class="pg wizpg" :data-key="view.key">
            <UiHero
              v-if="view.welcome" title="Let's get New Vegas ready."
              lead="A few steps: find the game, install the engine, pick a starting setup. Nothing in your game folder changes."
              note="About 5 minutes, plus the LOD build if you want it now."
            >
              <template #mark><LegacyHtml :html="view.mark" /></template>
              <template #action><UiButton kind="primary" lg label="Start" trail="chev" act="wizNext" /></template>
            </UiHero>
            <component :is="view.vue" v-else-if="view.vue" />
            <LegacyHtml v-else :html="view.body" />
          </div>
          <UiWizNav v-if="view.abar"><LegacyHtml :html="view.abar" /></UiWizNav>
          </div>
        </div>
      </div>
    </main>
    <UiFooter />
    <LegacyHtml :html="view.overlays" />
    <FolderPicker v-if="folderDlg" />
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
      <div class="mscroll" :class="{ withbar: !!view.abar }">
        <component :is="view.page" v-if="view.page" :key="view.key" />
        <LegacyHtml v-else :html="view.pageHtml" />
      </div>
      <LegacyHtml v-if="view.side" :html="view.side" />
      <UiActionBar v-if="view.changes === 'game'" label="Unsaved settings" note="Unsaved settings" version class="gbar">
        <UiButton kind="ghost" label="Revert" act="gsDiscard" />
        <UiButton kind="primary" icon="check" label="Apply" act="gsSave" />
      </UiActionBar>
      <UiActionBar
        v-else-if="view.changes === 'profile'" label="Changes" note="Unsaved changes" version
        :style="{ bottom: view.abar ? '56px' : '2px' }"
      >
        <UiButton kind="ghost" label="Discard" act="vDiscard" />
        <UiButton kind="primary" label="View changes" act="vChanges" />
        <UiButton kind="ghost" icon="x" act="vbarX" title="Dismiss" />
      </UiActionBar>
      <UiActionBar v-if="view.abar" label="Page actions"><LegacyHtml :html="view.abar" /></UiActionBar>
    </main>
    <UiFooter>
      <button
        type="button" class="btn ghost sm" data-act="changed" data-arg="" data-k="changed:"
        title="What this proposal changes compared with the current app"
      >
        Design notes
      </button>
      <button type="button" class="btn ghost sm" data-act="shortcuts" data-arg="" data-k="shortcuts:">
        <span class="kbd" style="margin:0">?</span><span>Shortcuts</span>
      </button>
    </UiFooter>
    <LegacyHtml :html="view.overlays" />
    <FolderPicker v-if="folderDlg" />
  </template>
</template>

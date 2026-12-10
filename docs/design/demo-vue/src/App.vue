<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The app shell: the same parts and order as the legacy appHTML(). A page in PAGES_VUE renders as a Vue component. -->
<script setup lang="ts">
import type { Component } from 'vue'
import { computed } from 'vue'
import { G, tick } from './bridge'
import { PAGES_VUE } from './pages'
import LegacyHtml from './ui/LegacyHtml.vue'

interface LegacyView { mode: 'legacy'; html: string }
interface AppView { mode: 'app'; page: Component | null; pageHtml: string; title: string; key: string; top: string; side: string; after: string; withbar: boolean; foot: string; overlays: string }

const QUIT = '<div class="wiz"><div class="inner" style="text-align:center;padding-top:160px"><h1>Raul’s Toolbox has closed</h1><p class="lead" style="margin:0 auto 18px">Your setup is saved.</p><button type="button" class="btn primary" data-act="reopen" data-arg="" data-k="reopen:">Open again</button></div></div>'
const view = computed((): LegacyView | AppView => {
  tick()
  const { S, U } = G
  if (U.quit || !S.wiz.done) {
    return {
      mode: 'legacy',
      html: U.quit
        ? QUIT
        : G.wizHTML(),
    }
  }
  const page = PAGES_VUE[U.page] ?? null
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
  const abar = G.ABAR
  const side = G.SIDE
  return {
    mode: 'app',
    page,
    pageHtml,
    title: G.pageTitle(),
    key: U.page,
    top: G.topHTML(),
    side: G.sideHTML(),
    after: `${side}${G.versionBar()}${abar
      ? `<div class="abar" role="toolbar" aria-label="Page actions">${abar}</div>`
      : ''}`,
    withbar: !!abar,
    foot: G.footHTML(),
    overlays: G.overlays(),
  }
})
</script>

<template>
  <LegacyHtml v-if="view.mode === 'legacy'" :html="view.html" />
  <template v-else>
    <LegacyHtml :html="view.top" />
    <LegacyHtml :html="view.side" />
    <main id="main" class="main" :aria-label="view.title">
      <div class="mscroll" :class="{ withbar: view.withbar }">
        <component :is="view.page" v-if="view.page" :key="view.key" />
        <LegacyHtml v-else :html="view.pageHtml" />
      </div>
      <LegacyHtml :html="view.after" />
    </main>
    <LegacyHtml :html="view.foot" />
    <LegacyHtml :html="view.overlays" />
  </template>
</template>

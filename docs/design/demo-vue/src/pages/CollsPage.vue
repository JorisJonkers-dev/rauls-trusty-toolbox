<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Collections, built only from the shared components. Without an open collection: the collections the person added, each
     with its state, a switch for all its mods and a click to open it; Import collection… is the page's one primary, the
     rest (from Nexus, export) is in the ⋮ menu, and the last row adds one more. -->
<script setup lang="ts">
import type { ActBtn } from '../parts/PageActs.vue'
import type { RowParts } from '../ui'
import { computed } from 'vue'
import { act, G, tick } from '../bridge'
import PageActs from '../parts/PageActs.vue'
import {
  UiAddRow,
  UiButton,
  UiChip,
  UiIcon,
  UiNotice,
  UiPage,
  UiPageBar,
  UiRow,
  UiRows,
  UiStatus,
  UiSwitch,
} from '../ui'

const LIST: RowParts = {
  lead: '24px',
  meta: ['200px'],
  sw: true,
  chev: true,
}
const BUTTONS: ActBtn[] = [
  {
    label: 'Import collection…',
    kind: 'primary',
    icon: 'plus',
    act: 'mlImport',
  },
  {
    label: 'Install from Nexus…',
    kind: 'ghost',
    act: 'nxcOpen',
    menuIcon: 'link',
  },
  {
    label: 'Export profile…',
    kind: 'ghost',
    act: 'mlExport',
    menuIcon: 'up',
  },
]
const v = computed(() => {
  tick()
  const p = G.P()
  if (!p) return null
  const rows = G.mlAll().map((L) => {
    const c = G.mlCounts(L, p)
    const [k, t] = G.mlStatus(L, p)
    const tot = L.mods.filter((m) => c.st.get(m.id) !== 'off' && c.st.get(m.id) !== 'built').length || 1
    const on = G.mlCollOn(L, p)
    return {
      id: L.id,
      name: L.name,
      desc: L.desc || L.name,
      run: k === 'run',
      text: t,
      x: c.present,
      of: tot,
      on,
      label: `${L.name}: ${on === true
        ? 'enabled'
        : on
          ? 'partly enabled'
          : 'disabled'}`,
    }
  })
  /* the install running in another collection (this page lists them all) */
  const r = G.mlRun()
  const L = r && G.mlGet(r.list)
  const banner = r && L
    ? {
        id: r.list,
        kind: r.state === 'error'
          ? 'err'
          : r.state === 'stopped'
            ? 'warn'
            : r.state === 'done'
              ? 'ok'
              : 'acc',
        text: r.state === 'running' && r.stopping
          ? `Stopping… · ${L.name}`
          : r.state === 'running'
            ? `Installing ${L.name} · ${r.i} of ${r.queue.length}`
            : r.state === 'stopped'
              ? `Install of ${L.name} stopped`
              : r.state === 'error'
                ? `Install of ${L.name} requires you`
                : `${L.name} is installed`,
        icon: r.state === 'running'
          ? 'refresh'
          : r.state === 'done'
            ? 'ok'
            : 'warn',
        spin: r.state === 'running',
      }
    : null
  return {
    rows,
    banner,
    count: G.plural(rows.length, 'collection'),
  }
})
</script>

<template>
  <UiPage v-if="v" id="mods-lists">
    <template #bar>
      <UiPageBar icon="box" title="Collections" :status="v.count">
        <template #actions><PageActs :buttons="BUTTONS" /></template>
      </UiPageBar>
    </template>

    <UiNotice v-if="v.banner" :kind="v.banner.kind as 'err'" :text="v.banner.text" :icon="v.banner.icon" :spin="v.banner.spin">
      <template #action><UiButton kind="primary" label="Show" act="mlOpen" :arg="v.banner.id" /></template>
    </UiNotice>

    <UiRows v-if="v.rows.length">
      <UiRow
        v-for="r in v.rows" :key="r.id" :parts="LIST" :name="r.name" :title="r.desc" click chev :data-collrow="r.id"
        @open="act('mlOpen', r.id)"
      >
        <template #lead><UiIcon name="box" :size="20" /></template>
        <template #meta0>
          <UiStatus v-if="r.run" kind="run" :label="r.text" />
          <UiChip v-else :x="r.x" :of="r.of" verb="installed" />
        </template>
        <template #sw>
          <UiSwitch v-if="r.on !== null" :model-value="r.on" :label="r.label" @update:model-value="act('mlCollSw', r.id)" />
        </template>
      </UiRow>
    </UiRows>

    <UiAddRow label="Install a collection" act="mlCatalog" k="addcoll" pop="dialog" />
  </UiPage>
</template>

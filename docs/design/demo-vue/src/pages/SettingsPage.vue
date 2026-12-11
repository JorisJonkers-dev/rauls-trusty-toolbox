<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Settings, built only from the shared components. General: where the games and the Toolbox's files are, and Nexus.
     More: appearance, updates and the advanced rows. -->
<script setup lang="ts">
import type { MenuItem, RowParts } from '../ui'
import { computed } from 'vue'
import { act, G, inp, tick } from '../bridge'
import {
  UiButton,
  UiField,
  UiFolder,
  UiGroup,
  UiIcon,
  UiLink,
  UiMore,
  UiPage,
  UiPageBar,
  UiRow,
  UiSeg,
  UiStatus,
  UiSwitch,
} from '../ui'

interface Loc {
  id: string
  name: string
  note: string
  path: string
  state: 'ok' | 'warn' | 'err' | 'run' | 'off'
  title: string
  fixed?: boolean
  space?: { free: number; need: number }
  none: string
  pick: boolean
  find: boolean
  act?: [icon: string, act: string, arg: string, title: string]
}
type Nexus
  = | { mode: 'checking' }
    | { mode: 'key'; replacing: boolean }
    | { mode: 'account'; name: string; plan: [string, string]; line: string; items: MenuItem[] }

function clean(p?: string): string {
  return p && !/\bnull\b|\bundefined\b/.test(p)
    ? p
    : ''
}

function locations(): { games: Loc[]; store: Loc[] } {
  const { S, J } = G
  const gp = S.g
  const loc = (
    id: string,
    name: string,
    note: string,
    path: string | undefined,
    state: Loc['state'],
    title: string,
    o: Partial<Loc> = {},
  ): Loc => {
    const looking = !!J[`find:${id}`]
    return {
      id,
      name,
      note,
      path: clean(path),
      state: looking ? 'run' : state,
      title: looking ? 'Looking…' : title,
      none: 'Not set',
      pick: false,
      find: false,
      ...o,
    }
  }
  const gameOk = G.gameOk()
  const fo3Ok = !!gp.fo3Path && !gp.scen.fo3
  const low = G.storeLow()
  const ttwPath = gp.ttwInstalled && gp.storePath
    ? `${gp.storePath}\\instance\\ttw`
    : ''
  const gameWhy = gameOk
    ? 'Found'
    : gp.gamePath && !gp.scen.game
      ? 'No game here'
      : 'Not found'
  return {
    games: [
      loc('fnv', 'Fallout: New Vegas', 'Required', gp.gamePath, gameOk ? 'ok' : 'err', gameWhy, { pick: true, find: true }),
      loc('fo3', 'Fallout 3', 'For TTW', gp.fo3Path, fo3Ok ? 'ok' : 'err', fo3Ok ? 'Found' : 'Not found', { pick: true, find: true }),
      loc('ttw', 'Tale of Two Wastelands', '', ttwPath, gp.ttwInstalled ? 'ok' : 'off', gp.ttwInstalled ? 'Installed' : 'Not installed', {
        none: 'Not installed',
        fixed: true,
        act: gp.ttwInstalled
          ? [
              'mods',
              'nav',
              'mods',
              'Show in Installed',
            ]
          : ['plus', 'ttwStart', '', 'Install…'],
      }),
    ],
    store: [
      loc('store', 'Storage folder', 'Mods, LOD and backups live here', gp.storePath, !gp.storePath
        ? 'off'
        : low ? 'warn' : 'ok', low
        ? `${gp.storeFree} GB free, low on space`
        : `${gp.storeFree} GB free`, {
        pick: true,
        space: { free: gp.storeFree ?? 0, need: 30 },
      }),
      loc('cache', 'Download cache', 'Downloaded archives wait here', gp.storePath
        ? `${gp.storePath}\\instance\\downloads`
        : '', gp.storePath ? 'ok' : 'off', 'Set', { fixed: true, none: 'Set once the storage folder is set' }),
    ],
  }
}

/* a path typed into a folder field: the demo knows the folders of FOLDERS; any other path is kept as typed */
function typed(id: string, path: string): void {
  const { S } = G
  const g = S.g
  const known = (G.FOLDERS[id] ?? []).find(([, p]) => p.toLowerCase() === path.toLowerCase())
  if (id === 'fnv') {
    g.gamePath = path
    g.gameOk = !!known?.[2]
    g.scen.game = !known?.[2]
  }
  if (id === 'fo3') {
    g.fo3Path = path
    g.scen.fo3 = !known?.[2]
  }
  if (id === 'store') {
    const dl = path.slice(0, 2).toUpperCase()
    const drive = (G.FOLDERS.store ?? []).find(([, p]) => p.slice(0, 2).toUpperCase() === dl)
    g.storePath = path
    g.storeFree = drive?.[3] ?? 142
    g.scen.disk = g.storeFree < 20
  }
  G.commit()
}
function opened(path: string): void {
  G.toast(`Opened ${path} in the file manager`)
  G.commit()
}

/* Nexus is one row. Without a key the key is checked by itself once typing stops, so there is no Connect button. */
function nexus(): Nexus {
  const { NX } = G
  const n = G.nxState()
  const ck = n.check
  const ph = NX.phase
  if (ph === 'saving') return { mode: 'checking' }
  if (!G.nxHas() || NX.replacing) return { mode: 'key', replacing: !!NX.replacing }
  const plan: [string, string] = ph === 'checking'
    ? ['run', 'Checking…']
    : ck === 'premium'
      ? ['ok', 'Premium']
      : ck === 'free'
        ? ['info', 'Free']
        : ck === 'refused' || ck === 'offline'
          ? ['warn', 'Not checked']
          : ['off', 'Key saved']
  const what = ck === 'premium'
    ? 'Downloads automatically'
    : ck === 'free'
      ? 'Manual download, the Toolbox picks the file up'
      : ck === 'refused'
        ? 'Nexus refused this key'
        : ck === 'offline'
          ? 'No connection to Nexus. The key is kept'
          : 'Not checked yet'
  const env = G.nxEnv()
  const items: MenuItem[] = [
    {
      label: 'Check now',
      icon: 'refresh',
      run: () => act('nxCheck', ''),
      dis: !!ph,
    },
    {
      label: 'Replace key',
      icon: 'edit',
      run: () => act('nxReplace', 'yes'),
      dis: env,
    },
    {
      label: 'Remove key…',
      icon: 'trash',
      run: () => act('nxRemove', ''),
      danger: true,
      dis: env,
    },
    { sep: true },
    {
      label: 'Kept in',
      note: G.nxKept()[0],
      icon: env ? 'lock' : 'key',
      dis: true,
    },
  ]
  const left = n.left
    ? `${n.left.h} requests left this hour`
    : ''
  return {
    mode: 'account',
    name: n.user || 'Nexus account',
    plan,
    line: [what, left].filter(Boolean).join(' · '),
    items,
  }
}

const v = computed(() => {
  tick()
  const { S, U } = G
  const o = U.secs
  if (o.s_game === undefined) {
    Object.assign(o, {
      s_game: true,
      s_store: true,
      s_look: true,
      s_upd: true,
      adv: true,
    })
  }
  const tab = U.ptab?.settings === 'more'
    ? 'more'
    : 'general'
  const { games, store } = locations()
  const groups: [string, string, Loc[]][] = [
    ['s_game', 'Game installations', games],
    ['s_store', 'Toolbox storage', store],
  ]
  return {
    tab,
    o,
    gp: S.g,
    groups,
    nx: nexus(),
  }
})
const open = (k: string): boolean => v.value.o[k] !== false
/* the grids of the lists on this page (grid.ts) */
const LOC: RowParts = { lead: '24px', acts: '112px' }
const NX: RowParts = {
  lead: '24px',
  tags: '140px',
  acts: '320px',
  menu: true,
}
const MORE: RowParts = { acts: 'max-content', sw: true }
function chanHelp(c?: string): string {
  return c === 'rolling'
    ? 'Rolling: the newest engine, dev and preview builds included. Not yet tested with this Toolbox.'
    : 'Stable: only engines this Toolbox has tested.'
}
</script>

<template>
  <UiPage id="settings">
    <template #bar>
      <UiPageBar
        icon="settings" title="Settings" status="Changes save as you go" :tab="v.tab"
        :tabs="[['general', 'General'], ['more', 'More']]" @update:tab="act('ptab', `settings:${$event}`)"
      />
    </template>

    <template v-if="v.tab === 'general'">
      <UiGroup v-for="[key, title, rows] in v.groups" :key="key" :title="title" :parts="LOC" :open="open(key)" @update:open="act('secS', key)">
        <UiFolder
          v-for="r in rows" :id="`loc-${r.id}`" :key="r.id" :label="r.note ? `${r.name} · ${r.note}` : r.name" :path="r.path"
          :none="r.none" :state="r.state" :why="r.space ? undefined : r.title" :find="r.find" :fixed="r.fixed"
          :space="r.space"
          @commit="typed(r.id, $event)" @browse="act('pickFolder', r.id)" @find="act('findFolder', r.id)" @open="opened(r.path)"
        >
          <template v-if="r.act" #extra>
            <UiButton kind="ghost" sm :icon="r.act[0]" :title="r.act[3]" @click="r.act && act(r.act[1], r.act[2])" />
          </template>
        </UiFolder>
      </UiGroup>

      <UiGroup title="Nexus Mods" :foldable="false" :parts="NX">
        <UiRow v-if="v.nx.mode === 'checking'" name="Automatic downloads" sub="Checking your key…" acts>
          <template #lead>
            <UiIcon name="dl" />
          </template>
          <template #acts>
            <UiStatus kind="run" label="Checking…" />
          </template>
        </UiRow>
        <UiRow v-else-if="v.nx.mode === 'key'" name="Automatic downloads" acts aw="320px">
          <template #lead>
            <UiIcon name="dl" />
          </template>
          <template #sub>
            Premium accounts download everything by themselves. <UiLink label="Get your key" @click="act('nxLink')" />
          </template>
          <template #acts>
            <UiField
              id="nxSet" type="password" icon="key" label="Nexus key" reveal
              @update:model-value="inp('nxKey', $event ?? '')" @enter="act('nxSave')"
            />
            <UiButton v-if="v.nx.replacing" kind="ghost" sm label="Cancel" @click="act('nxReplace', 'no')" />
          </template>
        </UiRow>
        <UiRow v-else :name="v.nx.name" :sub="v.nx.line" tags tw="140px" menu>
          <template #lead>
            <UiIcon name="user" />
          </template>
          <template #tags>
            <UiStatus :kind="v.nx.plan[0]" :label="v.nx.plan[1]" />
          </template>
          <template #menu>
            <UiMore :items="v.nx.items" title="More: replace, remove or check the key" />
          </template>
        </UiRow>
      </UiGroup>
    </template>

    <template v-else>
      <UiGroup title="Appearance" :parts="MORE" :open="open('s_look')" @update:open="act('secS', 's_look')">
        <UiRow name="Reduce motion" sub="Spinners pulse, bars stay still." sw>
          <template #sw>
            <UiSwitch :model-value="!v.gp.motion" label="Reduce motion" @update:model-value="act('gset', 'motion')" />
          </template>
        </UiRow>
        <UiRow name="High contrast" sub="Black background, outlines on every block." sw>
          <template #sw>
            <UiSwitch :model-value="!!v.gp.hc" label="High contrast" @update:model-value="act('gset', 'hc')" />
          </template>
        </UiRow>
        <UiRow name="Larger text" sw>
          <template #sw>
            <UiSwitch :model-value="!!v.gp.big" label="Larger text" @update:model-value="act('gset', 'big')" />
          </template>
        </UiRow>
      </UiGroup>
      <UiGroup title="Updates" :parts="MORE" :open="open('s_upd')" @update:open="act('secS', 's_upd')">
        <UiRow name="Check for updates when System opens" sub="At most once every 5 minutes." sw>
          <template #sw>
            <UiSwitch :model-value="!!v.gp.autoCheck" label="Check for updates automatically" @update:model-value="act('gset', 'autoCheck')" />
          </template>
        </UiRow>
        <UiRow name="Engine channel" :sub="chanHelp(v.gp.engChan)" acts>
          <template #acts>
            <UiSeg
:opts="[['stable', 'Stable'], ['rolling', 'Rolling']]" :model-value="v.gp.engChan || 'stable'" label="Engine channel"
              @update:model-value="act('engChan', $event)"
            />
          </template>
        </UiRow>
      </UiGroup>
      <UiGroup title="Advanced" :parts="MORE" :open="open('adv')" @update:open="act('secS', 'adv')">
        <UiRow name="Bug report" sub="One zip with versions, system and logs. Nothing is sent." acts>
          <template #acts>
            <UiButton sm icon="archive" label="Make a bug report…" @click="act('bundleOpen')" />
          </template>
        </UiRow>
        <UiRow name="Start setup again" sub="Forgets every choice and profile change, then runs setup from the start." acts>
          <template #acts>
            <UiButton sm danger icon="refresh" label="Start setup again…" @click="act('resetAll')" />
          </template>
        </UiRow>
      </UiGroup>
    </template>
  </UiPage>
</template>

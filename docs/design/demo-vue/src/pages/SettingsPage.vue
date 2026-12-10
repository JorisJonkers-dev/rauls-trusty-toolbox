<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Settings, built only from the shared components. General: where the games and the Toolbox's files are, and Nexus.
     More: appearance, updates and the advanced rows. -->
<script setup lang="ts">
import type { MenuItem } from '../legacy'
import { computed } from 'vue'
import { G, tick } from '../bridge'
import {
  UiButton,
  UiField,
  UiGroup,
  UiIcon,
  UiLink,
  UiPage,
  UiPageBar,
  UiPath,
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
  state: string
  title: string
  none: string
  pick: boolean
  find: boolean
  act?: [icon: string, act: string, arg: string, title: string]
}
type Nexus
  = | { mode: 'checking' }
    | { mode: 'key'; replacing: boolean }
    | { mode: 'account'; name: string; plan: [string, string]; line: string; menuOpen: boolean }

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
    state: string,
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
      loc('ttw', 'Tale of Two Wastelands', '', ttwPath, gp.ttwInstalled ? 'ok' : 'warn', gp.ttwInstalled ? 'Installed' : 'Not installed', {
        none: 'Not installed',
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
      loc('store', 'Storage folder', 'Mods, LOD and backups live here', gp.storePath, low ? 'warn' : 'ok', low
        ? `${gp.storeFree} GB free, low on space`
        : `${gp.storeFree} GB free`, { pick: true }),
      loc('cache', 'Download cache', 'Downloaded archives wait here', gp.storePath
        ? `${gp.storePath}\\instance\\downloads`
        : '', 'ok', 'Set', {
        act: [
          'ext',
          'openLink',
          'browse:cache',
          'Open folder',
        ],
      }),
    ],
  }
}

/* Nexus is one row. Without a key the key is checked by itself once typing stops, so there is no Connect button. */
function nexus(): Nexus {
  const { U, NX } = G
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
      act: 'nxCheck',
      arg: '',
      dis: !!ph,
    },
    {
      label: 'Replace key',
      icon: 'edit',
      act: 'nxReplace',
      arg: 'yes',
      dis: env,
    },
    {
      label: 'Remove key…',
      icon: 'trash',
      act: 'nxRemove',
      arg: '',
      danger: 1,
      dis: env,
    },
    { sep: 1 },
    {
      label: 'Kept in',
      note: G.nxKept()[0],
      icon: env ? 'lock' : 'key',
      act: 'noop',
      arg: '',
      dis: 1,
    },
  ]
  U.pactItems = items
  const left = n.left
    ? `${n.left.h} requests left this hour`
    : ''
  return {
    mode: 'account',
    name: n.user || 'Nexus account',
    plan,
    line: [what, left].filter(Boolean).join(' · '),
    menuOpen: U.menu?.anchor === 'pmenu:nx',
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
        icon="settings" title="Settings" status="Changes save as you go" tab-key="settings" :cur="v.tab"
        :tabs="[['general', 'General'], ['more', 'More']]"
      />
    </template>

    <template v-if="v.tab === 'general'">
      <UiGroup v-for="[key, title, rows] in v.groups" :key="key" :title="title" :arg="key" :open="open(key)">
        <UiRow v-for="r in rows" :key="r.id" :name="r.name" :note="r.note" acts aw="80px">
          <template #lead>
            <UiStatus :kind="r.state" :title="r.title" />
          </template>
          <template #sub>
            <UiPath :path="r.path" :none="r.none" />
            <UiLink v-if="r.pick" :label="r.path ? 'Change…' : 'Choose…'" act="pickFolder" :arg="r.id" />
          </template>
          <template #acts>
            <UiButton v-if="r.find" kind="ghost" icon="search" act="findFolder" :arg="r.id" :busy="r.state === 'run'" title="Find" />
            <UiButton v-if="r.act" kind="ghost" :icon="r.act[0]" :act="r.act[1]" :arg="r.act[2]" :title="r.act[3]" />
          </template>
        </UiRow>
      </UiGroup>

      <UiGroup title="Nexus Mods" arg="s_nexus" :foldable="false">
        <UiRow v-if="v.nx.mode === 'checking'" name="Automatic downloads" sub="Checking your key…" acts>
          <template #lead>
            <UiIcon name="dl" />
          </template>
          <template #acts>
            <UiStatus kind="run" label="Checking…" />
          </template>
        </UiRow>
        <UiRow v-else-if="v.nx.mode === 'key'" name="Automatic downloads" acts>
          <template #lead>
            <UiIcon name="dl" />
          </template>
          <template #sub>
            Premium accounts download everything by themselves. <UiLink label="Get your key" act="nxLink" />
          </template>
          <template #acts>
            <UiField id="nxSet" type="password" icon="key" ph="Paste your Nexus key" label="Nexus key" input="nxKey" k="nxkey" />
            <UiButton v-if="v.nx.replacing" kind="ghost" sm label="Cancel" act="nxReplace" arg="no" />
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
            <UiButton
              kind="ghost" icon="more" act="pmenu" arg="nx" k="pmenu:nx" pop="menu" :exp="v.nx.menuOpen"
              title="More: replace, remove or check the key"
            />
          </template>
        </UiRow>
      </UiGroup>
    </template>

    <template v-else>
      <UiGroup title="Appearance" arg="s_look" :open="open('s_look')">
        <UiRow name="Reduce motion" sub="Spinners pulse, bars stay still." sw>
          <template #sw>
            <UiSwitch :on="!v.gp.motion" act="gset" arg="motion" label="Reduce motion" />
          </template>
        </UiRow>
        <UiRow name="High contrast" sub="Black background, outlines on every block." sw>
          <template #sw>
            <UiSwitch :on="!!v.gp.hc" act="gset" arg="hc" label="High contrast" />
          </template>
        </UiRow>
        <UiRow name="Larger text" sw>
          <template #sw>
            <UiSwitch :on="!!v.gp.big" act="gset" arg="big" label="Larger text" />
          </template>
        </UiRow>
      </UiGroup>
      <UiGroup title="Updates" arg="s_upd" :open="open('s_upd')">
        <UiRow name="Check for updates when System opens" sub="At most once every 5 minutes." sw>
          <template #sw>
            <UiSwitch :on="!!v.gp.autoCheck" act="gset" arg="autoCheck" label="Check for updates automatically" />
          </template>
        </UiRow>
        <UiRow name="Engine channel" :sub="chanHelp(v.gp.engChan)" acts>
          <template #acts>
            <UiSeg :opts="[['stable', 'Stable'], ['rolling', 'Rolling']]" :value="v.gp.engChan || 'stable'" act="engChan" label="Engine channel" />
          </template>
        </UiRow>
      </UiGroup>
      <UiGroup title="Advanced" arg="adv" :open="open('adv')">
        <UiRow name="Bug report" sub="One zip with versions, system and logs. Nothing is sent." acts>
          <template #acts>
            <UiButton sm icon="archive" label="Make a bug report…" act="bundleOpen" />
          </template>
        </UiRow>
        <UiRow name="Start setup again" sub="Forgets every choice and profile change, then runs setup from the start." acts>
          <template #acts>
            <UiButton sm danger icon="refresh" label="Start setup again…" act="resetAll" />
          </template>
        </UiRow>
      </UiGroup>
    </template>
  </UiPage>
</template>

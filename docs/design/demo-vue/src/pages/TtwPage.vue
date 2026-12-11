<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Install Tale of Two Wastelands, built only from the shared components: four steps (Fallout 3, the TTW file, Install, Done)
     under the stepper, the step's own body, and the page actions in the page bar. -->
<script setup lang="ts">
import type { ActBtn } from '../parts/PageActs.vue'
import { computed } from 'vue'
import { act, G, tick } from '../bridge'
import { opened, typed } from '../parts/folders'
import { clockBar, jobOf } from '../parts/jobs'
import PageActs from '../parts/PageActs.vue'
import {
  UiButton,
  UiFolder,
  UiJobCard,
  UiNotice,
  UiPage,
  UiPageBar,
  UiRow,
  UiRows,
  UiStatus,
  UiStepper,
} from '../ui'

const INSTALL = [
  'Checking the Fallout 3 files',
  'Converting sound',
  'Building archives',
  'Patching plugins',
  'Installing TTW',
]

const v = computed(() => {
  tick()
  const { S, U, J, UT } = G
  const g = S.g
  const F = U.ttwFlow ?? (U.ttwFlow = { step: 0 })
  const s = F.step
  const fo3 = !!g.fo3Path && !g.scen.fo3
  const j = jobOf('ttw')
  const looking = !!J['find:fo3']
  const lookingFile = !!J['find:ttwfile']
  const fileOk = G.ttwFileOk()
  const room = G.ttwRoom(g.storeFree ?? 0)
  const k = j
    ? Math.min(4, Math.floor(j.p * 5))
    : 0
  const notes = [
    fo3
      ? 'Found'
      : 'Not found',
    'Found',
    j
      ? `${Math.round(j.p * 100)} %`
      : s > 2
        ? 'Done'
        : 'Waiting',
    s === 3
      ? (g.ttwUpdate
          ? 'Update available'
          : 'Up to date')
      : 'Waiting',
  ]
  const next: ActBtn | null = s === 0
    ? {
        label: 'Next: TTW file',
        kind: 'primary',
        act: 'ttwNext',
        dis: !fo3,
      }
    : s === 1
      ? {
          label: 'Next: Install',
          kind: 'primary',
          act: 'ttwNext',
          dis: !fileOk,
        }
      : s === 2
        ? (j
            ? null
            : {
                label: 'Install',
                kind: 'primary',
                act: 'ttwInstall',
                dis: !room,
              })
        : { label: 'Done', kind: 'primary', act: 'ttwClose' }
  const buttons: ActBtn[] = [
    ...(j
      ? [
          {
            label: 'Cancel',
            kind: 'ghost' as const,
            act: 'cancelJob',
            arg: 'ttw',
          },
        ]
      : [
          { label: 'Close', kind: 'ghost' as const, act: 'ttwClose' },
          ...(s > 0 && s < 3
            ? [
                { label: 'Back', kind: 'ghost' as const, act: 'ttwBack' },
              ]
            : []),
        ]),
    ...(next
      ? [next]
      : []),
  ]
  const filePlace = lookingFile
    ? 'Looking…'
    : UT.watch
      ? 'Waiting for the file'
      : 'No file yet'
  const fileState = lookingFile
    ? 'Looking…'
    : fileOk
      ? 'Found'
      : UT.watch
        ? 'Watching Downloads'
        : 'Not found'
  return {
    s,
    j,
    buttons,
    notes,
    bad: s === 0 && !fo3
      ? [0]
      : [],
    fo3,
    fo3Path: g.fo3Path && !/\bnull\b|\bundefined\b/.test(g.fo3Path)
      ? g.fo3Path
      : '',
    fo3State: looking
      ? 'run' as const
      : fo3
        ? 'ok' as const
        : 'err' as const,
    fo3Why: looking
      ? 'Looking…'
      : fo3
        ? 'Found'
        : 'Not found · No Fallout 3 folder found',
    file: {
      ok: fileOk,
      path: fileOk
        ? (UT.path || `C:\\Users\\Player\\Downloads\\${g.ttwFile}`)
        : '',
      state: lookingFile || (!fileOk && UT.watch)
        ? 'run' as const
        : fileOk
          ? 'ok' as const
          : 'err' as const,
      why: fileOk || fileState === filePlace
        ? fileState
        : `${fileState} · ${filePlace}`,
      busy: lookingFile,
    },
    room,
    free: g.storeFree ?? 0,
    stepTitle: INSTALL[k] ?? '',
    bar: j
      ? clockBar(j, `Step ${Math.min(5, Math.floor(j.p * 5) + 1)} of 5`)
      : {},
    ver: g.ttwVer ?? '',
  }
})
/* a finished step of the stepper goes back to it, the way Back does */
function go(i: number): void {
  if (v.value.j) return
  for (let n = v.value.s; n > i; n--) act('ttwBack')
}
</script>

<template>
  <UiPage id="ttw">
    <template #bar>
      <UiPageBar icon="ttw" title="Install Tale of Two Wastelands" :status="`Step ${v.s + 1} of 4`">
        <template #actions><PageActs :buttons="v.buttons" /></template>
      </UiPageBar>
    </template>

    <UiStepper :steps="G.TTW_STEPS" :cur="v.s" :notes="v.notes" :bad="v.bad" label="Steps" @go="go" />

    <template v-if="v.s === 0">
      <UiFolder
        id="ttw-fo3" label="Fallout 3" :path="v.fo3Path" :state="v.fo3State" :why="v.fo3Why" find
        @commit="typed('fo3', $event)" @browse="act('pickFolder', 'fo3')" @find="act('findFolder', 'fo3')"
        @open="opened(v.fo3Path)"
      />
      <UiNotice
        v-if="!v.fo3" kind="info" inline text="TTW requires Fallout 3 GOTY installed. Steam and GOG copies both work."
      />
    </template>

    <template v-else-if="v.s === 1">
      <UiFolder
        id="ttw-file" label="TTW installer file" :path="v.file.path" :state="v.file.state" :why="v.file.why" find fixed
        @find="act('ttwFind')" @open="opened(v.file.path)"
      >
        <template #extra>
          <UiButton kind="ghost" sm icon="link" label="Get the file" act="openLink" arg="ttwsite" />
          <UiButton kind="ghost" sm icon="folder" title="Browse for the file" @click="act('pickFolder', 'ttwfile')" />
        </template>
      </UiFolder>
      <UiNotice
        v-if="!v.file.ok" kind="info" inline
        text="Download the TTW installer file, then Browse to it or let Find look in your Downloads."
      />
    </template>

    <template v-else-if="v.s === 2">
      <UiJobCard v-if="v.j" kind="refresh" :title="v.stepTitle" :bar="v.bar" />
      <template v-else>
        <UiRows>
          <UiRow name="Space needed">
            <template #meta0>
              <UiStatus v-if="v.room" kind="ok" :label="`25 GB of ${v.free} GB free`" />
              <UiStatus v-else kind="fail" :label="`25 GB, only ${v.free} GB free`" />
            </template>
          </UiRow>
          <UiRow name="Takes about" :meta="['22 min']" />
          <UiRow name="Lands in" :meta="['Installed, pinned at the top']" />
        </UiRows>
        <UiNotice v-if="!v.room" kind="err" text="Not enough space" details="Free some space or move the Toolbox storage.">
          <template #action><UiButton label="Change storage" act="pickFolder" arg="store" /></template>
          <template #more><UiButton label="Free up space…" act="openLink" arg="browse:cache" /></template>
        </UiNotice>
      </template>
    </template>

    <UiNotice
      v-else kind="ok" :text="`Tale of Two Wastelands ${v.ver} is in your mods`"
      details="Enable or disable it per profile in Installed."
    />
  </UiPage>
</template>

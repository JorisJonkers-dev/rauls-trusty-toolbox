<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The actions at the right end of a page bar, the way every page shows them: the one primary button (else the first
     secondary), and every other action in the ⋮ menu. The menu itself is drawn by the legacy overlay from U.pactItems. -->
<script setup lang="ts">
import { computed } from 'vue'
import { G, tick } from '../bridge'
import { UiButton } from '../ui'

export interface ActBtn {
  label: string
  kind: 'primary' | 'sec' | 'ghost'
  act: string
  arg?: string | undefined
  dis?: boolean | undefined
  title?: string | undefined
  /* icon: the icon of the main button only */
  icon?: string | undefined
  /* in the ⋮ menu: its icon, and a separator above it */
  menuIcon?: string | undefined
  sep?: boolean | undefined
}
const p = defineProps<{ buttons: ActBtn[] }>()
const v = computed(() => {
  tick()
  const main = p.buttons.find((b) => b.kind === 'primary') ?? p.buttons.find((b) => b.kind === 'sec') ?? null
  const rest = p.buttons.filter((b) => b !== main)
  G.U.pactItems = rest.flatMap((b) => [
    ...(b.sep
      ? [
          { sep: 1 },
        ]
      : []),
    {
      label: b.label,
      icon: b.menuIcon ?? '',
      act: b.act,
      arg: b.arg ?? '',
      dis: !!b.dis,
      title: b.title,
    },
  ])
  return { main, more: rest.length > 0, open: G.U.menu?.anchor === 'pmenu:x' }
})
</script>

<template>
  <UiButton
    v-if="v.main" kind="primary" :icon="v.main.icon" :label="v.main.label" :act="v.main.act" :arg="v.main.arg"
    :dis="v.main.dis" :title="v.main.title"
  />
  <UiButton v-if="v.more" kind="ghost" icon="more" act="pmenu" arg="x" pop="menu" :exp="v.open" title="More actions" />
</template>

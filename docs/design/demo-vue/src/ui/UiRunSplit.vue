<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's Run button with its settings (runSplit, approved A): one accent button in two halves; the caret opens the
     run's settings menu (anchored at pmenu:<menu>). -->
<script setup lang="ts">
import { computed } from 'vue'
import { G, tick } from '../bridge'
import UiButton from './UiButton.vue'

const p = withDefaults(defineProps<{
  label?: string | undefined
  icon?: string | undefined
  act: string
  arg?: string | undefined
  menu: string
  menuTitle?: string | undefined
  dis?: boolean | undefined
  busy?: boolean | undefined
  title?: string | undefined
}>(), {
  label: 'Run',
  icon: 'play',
  arg: '',
  menuTitle: 'Settings of the run',
})
const open = computed(() => {
  tick()
  return G.U.menu?.anchor === `pmenu:${p.menu}`
})
</script>

<template>
  <span class="pacts split run">
    <UiButton kind="primary" :label="label" :icon="icon" :act="act" :arg="arg" :dis="dis" :busy="busy" :title="title" />
    <UiButton
      kind="primary" icon="chevd" act="pmenu" :arg="menu" :k="`pmenu:${menu}`" pop="menu" :exp="open" :title="menuTitle"
      :dis="busy"
    />
  </span>
</template>

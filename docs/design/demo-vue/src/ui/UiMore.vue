<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's overflow menu (⋮): the menu opens at the button with the given items. -->
<script setup lang="ts">
import type { MenuItem } from '../legacy'
import { computed } from 'vue'
import { G, tick } from '../bridge'
import UiButton from './UiButton.vue'

const p = defineProps<{ id: string; items: MenuItem[]; title: string }>()
const open = computed(() => {
  tick()
  return G.U.menu?.anchor === `pmenu:${p.id}`
})
/* the legacy menu reads the items of the page menu when it opens */
function arm(): void {
  G.U.pactItems = p.items
}
</script>

<template>
  <span class="ui-more" @pointerdown.capture="arm" @keydown.capture="arm">
    <UiButton kind="ghost" icon="more" act="pmenu" :arg="id" :k="`pmenu:${id}`" pop="menu" :exp="open" :title="title" />
  </span>
</template>

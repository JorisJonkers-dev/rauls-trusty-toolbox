<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's top bar: the brand, Back and Forward, the profile chip, search, and Play (#play). Setup passes setup: only the
     brand and a Setup chip. -->
<script setup lang="ts">
import UiButton from './UiButton.vue'
import UiIcon from './UiIcon.vue'

defineProps<{
  setup?: boolean | undefined
  profile?: string | undefined
  canBack?: boolean | undefined
  canFwd?: boolean | undefined
  profileOpen?: boolean | undefined
}>()
</script>

<template>
  <header class="top">
    <div class="brand"><UiIcon name="app" :size="22" />Raul's Toolbox</div>
    <span v-if="setup" class="tchip still">Setup</span>
    <template v-else>
      <span class="hnav" role="group" aria-label="History">
        <UiButton kind="ghost" place="nav" icon="back" act="histBack" k="histback" title="Back (Alt+Left)" :dis="!canBack" />
        <UiButton kind="ghost" place="nav" icon="chev" act="histFwd" title="Forward (Alt+Right)" :dis="!canFwd" />
      </span>
      <button
        type="button" class="tchip" data-act="profMenu" data-arg="top" data-k="profMenu:top" aria-haspopup="menu"
        :aria-expanded="!!profileOpen"
      >
        <UiIcon name="user" :size="16" />Profile <b>{{ profile }}</b><UiIcon name="chevd" :size="14" />
      </button>
    </template>
    <span class="tsp" />
    <template v-if="!setup">
      <button type="button" class="srchbtn" data-act="palette" data-arg="" data-k="palette:">
        <UiIcon name="search" :size="16" /><span>Search</span><span class="kbd">Ctrl K</span>
      </button>
      <span class="tplay"><slot name="play" /></span>
    </template>
  </header>
</template>

<style>
.tchip.still {
  cursor: default;
}
</style>

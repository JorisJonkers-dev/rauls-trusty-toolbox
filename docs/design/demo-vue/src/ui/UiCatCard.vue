<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's catalog card: icon and title, one description line, meta on the left, the action in a fixed slot. -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

withDefaults(defineProps<{ icon?: string | undefined; title: string; desc: string; meta: string; done?: boolean | undefined }>(), { icon: 'box' })
</script>

<template>
  <div class="pcard cat" :class="{ done }">
    <span class="pt"><span class="muted ui-ico"><UiIcon :name="icon" /></span>{{ title }}</span>
    <span class="pd" :title="desc">{{ desc }}</span>
    <span class="pf"><span class="pm muted">{{ meta }}</span><span class="pa"><slot /></span></span>
  </div>
</template>

<style>
.ui-ico {
  display: inline-flex;
}
</style>

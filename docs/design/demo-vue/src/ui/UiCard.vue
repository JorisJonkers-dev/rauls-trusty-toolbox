<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The one card (approved C, the job card shell): rounded 6px; a head line with icon, title, state and at most one action. -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

defineProps<{ icon?: string | undefined; title?: string | undefined }>()
</script>

<template>
  <div class="card sunk jcard ui-card">
    <div v-if="title || icon" class="jh">
      <span v-if="icon" class="jk"><UiIcon :name="icon" /></span><b class="jt">{{ title }}</b><slot name="state" />
      <span v-if="$slots.action" class="ja"><slot name="action" /></span>
    </div>
    <slot />
  </div>
</template>

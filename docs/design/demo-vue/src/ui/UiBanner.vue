<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's banner: icon, title, one line under it, actions on the right. kind: info | ok | warn | err. -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

defineProps<{ kind: 'info' | 'ok' | 'warn' | 'err'; icon: string; title: string; text?: string | undefined }>()
</script>

<template>
  <div class="banner" :class="kind" :role="kind === 'err' || kind === 'warn' ? 'alert' : 'status'">
    <span class="bi"><UiIcon :name="icon" :size="22" /></span>
    <div><div class="bt">{{ title }}</div><div v-if="text" class="bs">{{ text }}</div></div>
    <div v-if="$slots.default" class="ba"><slot /></div>
  </div>
</template>

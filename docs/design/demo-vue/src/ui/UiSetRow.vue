<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- One setting: its label on the left (with a muted status, e.g. Needs engine support), its control on the right.
     state: the word before a switch (On, Off). The control goes in #default; #before holds a button before it. -->
<script setup lang="ts">
import UiStatus from './UiStatus.vue'

defineProps<{ label: string; need?: string | undefined; state?: string | undefined; title?: string | undefined }>()
</script>

<template>
  <div class="grow">
    <span class="gl" :title="title">{{ label }}<UiStatus v-if="need" kind="off" :label="need" /></span>
    <span class="gc"><slot name="before" /><span v-if="state" class="swt">{{ state }}</span><slot /></span>
  </div>
</template>

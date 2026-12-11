<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- One setting: its label on the left (with a muted status, e.g. Needs engine support), its control on the right.
     state: the word before a switch (On, Off). The control goes in #default; #before holds a button before it. -->
<script setup lang="ts">
import UiStatus from './UiStatus.vue'

defineProps<{
  label: string
  need?: string | undefined
  state?: string | undefined
  title?: string | undefined
  /* help: what the setting does, a muted line under the label; err: a problem with its value, under that */
  help?: string | undefined
  err?: string | undefined
}>()
</script>

<template>
  <div class="grow">
    <span class="gl" :title="title">{{ label }}<UiStatus v-if="need" kind="off" :label="need" inline /><span v-if="help" class="muted ui-help">{{ help }}</span><span v-if="err" class="ui-err"><UiStatus kind="err" :label="err" inline /></span></span>
    <span class="gc"><slot name="before" /><span v-if="state" class="swt">{{ state }}</span><slot /></span>
  </div>
</template>

<style>
/* the help line sits under the label */
.grow .gl > .ui-help,
.grow .gl > .ui-err {
  display: block;
  font-size: .85rem;
}
</style>

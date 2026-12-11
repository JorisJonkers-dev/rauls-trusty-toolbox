<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's segmented control: a short choice between two or three values, each with an optional count.
     v-model holds the value. -->
<script setup lang="ts">
defineProps<{
  opts: [value: string, label: string, count?: number][]
  label: string
  /* caption: a muted line of words above the control, what the choice is for */
  caption?: string | undefined
}>()
const value = defineModel<string>({ required: true })
</script>

<template>
  <span v-if="caption" class="muted ui-segcap">{{ caption }}</span>
  <div class="segc" role="group" :aria-label="label">
    <button v-for="[v, t, n] in opts" :key="v" type="button" :aria-pressed="v === value" @click="value = v">
      {{ n === undefined ? t : `${t} ` }}<b v-if="n !== undefined">{{ n }}</b>
    </button>
  </div>
</template>

<style>
.ui-segcap {
  display: block;
  margin-bottom: var(--ui-gap-s);
}
</style>

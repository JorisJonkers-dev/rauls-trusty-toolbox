<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's segmented control: a short choice between two or three values, each with an optional count.
     v-model holds the value. -->
<script setup lang="ts">
defineProps<{ opts: [value: string, label: string, count?: number][]; label: string }>()
const value = defineModel<string>({ required: true })
</script>

<template>
  <div class="segc" role="group" :aria-label="label">
    <button v-for="[v, t, n] in opts" :key="v" type="button" :aria-pressed="v === value" @click="value = v">
      {{ n === undefined ? t : `${t} ` }}<b v-if="n !== undefined">{{ n }}</b>
    </button>
  </div>
</template>

<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The choice cards (copts): one radio per option, each a bold line and a muted line under it. v-model is the value. -->
<script setup lang="ts">
defineProps<{ opts: [value: string, title: string, text: string][]; label: string }>()
const value = defineModel<string>({ required: true })
</script>

<template>
  <div class="copts" role="radiogroup" :aria-label="label">
    <button v-for="[v, t, x] in opts" :key="v" type="button" class="copt" role="radio" :aria-checked="v === value" @click="value = v">
      <span class="rd" aria-hidden="true" /><span><b>{{ t }}</b><span class="muted">{{ x }}</span></span>
    </button>
  </div>
</template>

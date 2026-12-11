<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The footer of a Setup step: Back, then Skip (only when skip is set, for optional steps), then Next. It owns the order;
     the step decides what each one does. Next is the shared one: never disabled, red and shaking when pressed early (blocked). -->
<script setup lang="ts">
import UiButton from './UiButton.vue'
import UiNextButton from './UiNextButton.vue'
import UiWizNav from './UiWizNav.vue'

withDefaults(defineProps<{
  ready: boolean
  label?: string | undefined
  busy?: boolean | undefined
  skip?: boolean | undefined
  back?: boolean | undefined
}>(), { back: true })
const emit = defineEmits<{ back: []; skip: []; next: []; blocked: [] }>()
</script>

<template>
  <UiWizNav>
    <template v-if="back" #back><UiButton kind="ghost" icon="back" label="Back" @click="emit('back')" /></template>
    <UiButton v-if="skip" kind="ghost" label="Skip" @click="emit('skip')" />
    <UiNextButton :ready="ready" :label="label" :busy="busy" @next="emit('next')" @blocked="emit('blocked')" />
  </UiWizNav>
</template>

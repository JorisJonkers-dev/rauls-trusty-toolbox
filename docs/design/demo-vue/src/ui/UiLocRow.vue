<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's path row (locRow): the leading status icon, the name and its note, then the path (cut at the start) with
     the pencil to change it, or "Choose…" when none is set; row actions on the right. -->
<script setup lang="ts">
import UiButton from './UiButton.vue'
import UiRow from './UiRow.vue'
import UiStatus from './UiStatus.vue'

withDefaults(defineProps<{
  name: string
  note?: string | undefined
  path?: string | undefined
  none?: string | undefined
  state: string
  why: string
  pick?: boolean | undefined
}>(), { path: '', none: 'Not set' })
const emit = defineEmits<{ pick: []; copy: [] }>()
</script>

<template>
  <UiRow :name="name" :note="note" acts aw="112px" cls="loc">
    <template #lead><UiStatus :kind="state" :title="why" :size="18" /></template>
    <template #extra>
      <div class="lpl">
        <button v-if="path" type="button" class="lp mono" :title="`${path} (click to copy)`" @click="emit('copy')">{{ path }}</button>
        <span v-else class="lp muted">{{ none }}</span>
        <template v-if="pick">
          <UiButton v-if="path" kind="ghost" sm icon="edit" :title="`Change the folder for ${name}`" @click="emit('pick')" />
          <UiButton v-else kind="ghost" sm label="Choose…" @click="emit('pick')" />
        </template>
      </div>
    </template>
    <template #acts><slot /></template>
  </UiRow>
</template>

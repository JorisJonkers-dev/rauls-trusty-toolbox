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
  pick?: string | undefined
}>(), { path: '', none: 'Not set' })
</script>

<template>
  <UiRow :name="name" :note="note" acts aw="112px" cls="loc">
    <template #lead><UiStatus :kind="state" :title="why" :size="18" /></template>
    <template #extra>
      <div class="lpl">
        <button v-if="path" type="button" class="lp mono" data-act="copyPath" :data-arg="path" :title="`${path} (click to copy)`">{{ path }}</button>
        <span v-else class="lp muted">{{ none }}</span>
        <template v-if="pick">
          <UiButton v-if="path" kind="ghost" sm icon="edit" act="pickFolder" :arg="pick" :title="`Change the folder for ${name}`" />
          <UiButton v-else kind="ghost" sm label="Choose…" act="pickFolder" :arg="pick" />
        </template>
      </div>
    </template>
    <template #acts><slot /></template>
  </UiRow>
</template>

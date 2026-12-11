<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The one page bar (approved B): icon, title, chips, status, actions on the right; then the tabs; then the list tools,
     search on the left and filters floating right. tabs: [id, label, count?]; v-model:tab is the current tab id; back shows the Back button, which emits back. -->
<script setup lang="ts">
import UiButton from './UiButton.vue'
import UiIcon from './UiIcon.vue'

defineProps<{
  icon?: string | undefined
  title: string
  status?: string | undefined
  back?: boolean | undefined
  tabs?: [string, string, number?][] | undefined
}>()
const emit = defineEmits<{ back: [] }>()
const tab = defineModel<string>('tab')
</script>

<template>
  <div class="pbar" :class="{ 'has-tabs': tabs && tabs.length, 'has-list': !!$slots.search || !!$slots.filters }">
    <div class="pbl1">
      <UiButton v-if="back" kind="ghost" icon="back" title="Back" @click="emit('back')" />
      <span v-else-if="icon" class="pbi"><UiIcon :name="icon" :size="20" /></span>
      <h1 class="pbt">{{ title }}</h1>
      <slot name="chips" />
      <span v-if="status" class="pbs">{{ status }}</span>
      <span class="pbsp" />
      <slot name="actions" />
    </div>
    <div v-if="tabs && tabs.length" class="pbtabs" role="tablist">
      <button
        v-for="[id, label, n] in tabs" :key="id" type="button" role="tab" :aria-selected="id === tab"
        @click="tab = id"
      >
        {{ label }}<i v-if="n !== undefined" class="cnt">{{ n }}</i>
      </button>
    </div>
    <div v-if="$slots.search || $slots.filters" class="pblist">
      <slot name="search" /><span class="pbsp" /><slot name="filters" />
    </div>
  </div>
</template>

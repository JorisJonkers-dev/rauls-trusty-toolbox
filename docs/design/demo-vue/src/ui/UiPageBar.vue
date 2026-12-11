<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The one page bar (approved B): icon, title, chips, status, actions on the right; then the tabs; then the list tools,
     search on the left and filters floating right. The status is a text, or the #status slot (UiStatus), and an optional muted note after it. tabs: [id, label, count?]; v-model:tab is the current tab id; back shows the Back button, which emits back. -->
<script setup lang="ts">
import UiButton from './UiButton.vue'
import UiDot from './UiDot.vue'
import UiIcon from './UiIcon.vue'

defineProps<{
  icon?: string | undefined
  title: string
  status?: string | undefined
  /* note: a muted line after the status (Checked 2 min ago) */
  note?: string | undefined
  back?: boolean | undefined
  tabs?: [string, string, number?][] | undefined
  /* dots: the attention dot of a tab, by tab id */
  dots?: Record<string, { sev: 'warn' | 'err'; why: string } | undefined> | undefined
  /* tabs: [id, label, count, dot]: the dot is the shared attention dot with its reason */
  tabs?: [string, string, (number | undefined)?, ({ sev: 'warn' | 'err'; why: string } | undefined)?][] | undefined
  /* count: the result count of the list tools, after the filters (3 versions, 2 of 5) */
  count?: string | undefined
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
      <span v-if="status || $slots.status || note" class="pbs">
        <slot name="status">{{ status }}</slot><span v-if="note" class="muted ui-pbn">{{ note }}</span>
      </span>
      <span class="pbsp" />
      <slot name="actions" />
    </div>
    <div v-if="tabs && tabs.length" class="pbtabs" role="tablist">
      <button
        v-for="[id, label, n, dot] in tabs" :key="id" type="button" role="tab" :aria-selected="id === tab"
        @click="tab = id"
      >
        {{ label }}<i v-if="n !== undefined" class="cnt">{{ n }}</i>
        <UiDot v-if="dots?.[id]" :sev="dots[id].sev" :why="dots[id].why" />
        {{ label }}<i v-if="n !== undefined" class="cnt">{{ n }}</i><UiDot v-if="dot" :sev="dot.sev" :why="dot.why" />
      </button>
    </div>
    <div v-if="$slots.search || $slots.filters" class="pblist">
      <slot name="search" /><span class="pbsp" /><slot name="filters" />
      <span v-if="count" class="fbn cnt" role="status">{{ count }}</span>
    </div>
  </div>
</template>

<style>
.pbs {
  display: inline-flex;
  align-items: center;
  gap: 8px;
}
</style>

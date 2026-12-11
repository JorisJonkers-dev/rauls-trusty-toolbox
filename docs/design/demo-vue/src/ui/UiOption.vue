<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- One option of an installer: a radio (pick one) or a checkbox (pick any), a picture of it, its name, why it is chosen and
     where the choice comes from. A locked option cannot be changed. The picture is drawn from hue, so each option has its
     own colour until the mod's real pictures are shown. -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'
import UiTag from './UiTag.vue'

defineProps<{
  kind: 'one' | 'many'
  on: boolean
  name: string
  hue: number
  why?: string | undefined
  /* tag: who chose it (WSG, Recommended, Required) */
  tag?: string | undefined
  lock?: boolean | undefined
}>()
const emit = defineEmits<{ pick: [] }>()
</script>

<template>
  <div
    class="orow ui-opt" :class="{ lock }" :role="kind === 'one' ? 'radio' : 'checkbox'" :aria-checked="on" tabindex="0"
    @click="emit('pick')" @keydown.enter.prevent="emit('pick')" @keydown.space.prevent="emit('pick')"
  >
    <span class="chk" :class="[kind, { on }]"><UiIcon v-if="on" name="check" :size="12" /></span>
    <span class="thumb" :style="{ background: `linear-gradient(135deg,hsl(${hue},40%,35%),hsl(${hue + 60},45%,22%))` }" />
    <span class="nm">{{ name }}<UiIcon v-if="lock" name="lock" :size="12" cls="muted" /></span>
    <span class="muted ow" :title="why">{{ why }}</span>
    <span><UiTag v-if="tag && on" :label="tag" /></span>
  </div>
</template>

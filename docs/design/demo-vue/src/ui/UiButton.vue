<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The one button. kind: primary | sec | ghost. No label: an icon button (give a title). -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

withDefaults(defineProps<{
  label?: string
  kind?: 'primary' | 'sec' | 'ghost'
  icon?: string
  act?: string
  arg?: string | number
  k?: string
  dis?: boolean
  sm?: boolean
  danger?: boolean
  title?: string
  pop?: 'menu' | 'listbox' | 'dialog'
  exp?: boolean
  busy?: boolean
}>(), { kind: 'sec', arg: '' })
</script>

<template>
  <button
    type="button" class="btn" :class="[kind, { sm, danger, icon: !label, busy }]" :data-act="act" :data-arg="arg"
    :data-k="k || (act ? `${act}:${arg}` : undefined)" :disabled="dis || busy" :title="title"
    :aria-label="label ? undefined : title" :aria-haspopup="pop" :aria-expanded="pop ? exp : undefined"
  >
    <UiIcon v-if="icon" :name="busy ? 'refresh' : icon" /><span v-if="label">{{ label }}</span>
  </button>
</template>

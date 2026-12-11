<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's button (Buttons). kind: primary | sec | ghost; danger is the one delete button; sm is the compact 28px;
     no label draws the icon button (give a title); busy swaps the icon for the spinner and adds the dots. -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

withDefaults(defineProps<{
  label?: string | undefined
  kind?: 'primary' | 'sec' | 'ghost' | undefined
  icon?: string | undefined
  act?: string | undefined
  arg?: string | number | undefined
  k?: string | undefined
  dis?: boolean | undefined
  sm?: boolean | undefined
  lg?: boolean | undefined
  danger?: boolean | undefined
  title?: string | undefined
  pop?: 'menu' | 'listbox' | 'dialog' | undefined
  exp?: boolean | undefined
  busy?: boolean | undefined
}>(), { kind: 'sec', arg: '' })
</script>

<template>
  <button
    type="button" class="btn" :class="[kind, { sm, lg, danger, icon: !label, busy }]" :data-act="act" :data-arg="arg"
    :data-k="k || (act ? `${act}:${arg}` : undefined)" :disabled="dis || busy" :title="title"
    :aria-label="label ? undefined : title" :aria-haspopup="pop" :aria-expanded="pop ? exp : undefined"
  >
    <UiIcon v-if="icon" :name="busy ? 'refresh' : icon" />
    <span v-if="label">{{ busy ? label.replace(/[….]+$/, '') : label }}<span v-if="busy" class="dots" aria-hidden="true" /></span>
  </button>
</template>

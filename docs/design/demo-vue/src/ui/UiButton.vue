<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's button (Buttons). kind: primary | sec | ghost; danger is the one delete button; sm is the compact 28px;
     no label draws the icon button (give a title); busy swaps the icon for the spinner and adds the dots;
     the default slot holds custom content (a key cap) in place of a label. -->
<script setup lang="ts">
import type { Verb } from './actions'
import { computed } from 'vue'
import { ACTIONS } from './actions'
import UiIcon from './UiIcon.vue'

const p = withDefaults(defineProps<{
  verb?: Verb | undefined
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
  /* trail: an icon after the text, as the chevron on Next */
  trail?: string | undefined
}>(), { kind: 'sec', arg: '' })
/* a verb gives the icon, the label and the busy label */
const ico = computed(() => p.icon ?? (p.verb ? ACTIONS[p.verb][0] : undefined))
const text = computed(() => p.verb
  ? (p.busy
      ? ACTIONS[p.verb][2]
      : p.label ?? ACTIONS[p.verb][1])
  : p.label)
</script>

<template>
  <button
    type="button" class="btn" :class="[kind, { sm, lg, danger, icon: !text, busy }]" :data-act="act" :data-arg="arg"
    :data-k="k || (act ? `${act}:${arg}` : undefined)" :disabled="dis || busy" :title="title"
    :aria-label="text ? undefined : title" :aria-haspopup="pop" :aria-expanded="pop ? exp : undefined"
  >
    <UiIcon v-if="ico" :name="busy ? 'refresh' : ico" />
    <slot />
    <span v-if="text">{{ busy ? text.replace(/[….]+$/, '') : text }}<span v-if="busy" class="dots" aria-hidden="true" /></span>
    <UiIcon v-if="trail && !busy" :name="trail" />
  </button>
</template>

<style>
.btn {
  &.lg {
    height: 44px;
    padding: 0 34px;
    font-size: 1rem;
    min-width: 180px;
    justify-content: center;
  }

  /* a primary button that cannot go on yet */
  &.primary.danger {
    background: var(--err);
    border-color: var(--err);
    color: #fff;
  }
}
</style>

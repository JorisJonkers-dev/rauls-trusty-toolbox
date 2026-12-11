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
  /* nudge: an accent ring that pulses three times, on the control that unblocks a step */
  nudge?: boolean | undefined
  /* pressed: a toggle button that is on (Show advanced settings): the selected look and aria-pressed */
  pressed?: boolean | undefined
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
    type="button" class="btn" :data-act="act" :data-arg="arg"
    :class="[kind, { sm, lg, danger, 'icon': !text, busy, 'ui-nudge': nudge, 'ui-on': pressed }]"
    :data-k="k || (act ? `${act}:${arg}` : undefined)" :disabled="dis || busy" :title="title"
    :aria-label="text ? undefined : title" :aria-pressed="pressed" :aria-haspopup="pop"
    :aria-expanded="pop ? exp : undefined"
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
    color: var(--ui-on-danger);
  }
}

/* a toggle button that is on */
.btn.ui-on {
  background: var(--sel);
  box-shadow: none;
  color: var(--text);
}

/* attention: the control that unblocks a step pulses an accent ring */
.btn.ui-nudge {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
  animation: ui-nudge 1.2s ease-out 3;
  color: var(--text);
}

@keyframes ui-nudge {
  0% {
    box-shadow: 0 0 0 0 color-mix(in srgb, var(--accent) 55%, transparent);
  }

  100% {
    box-shadow: 0 0 0 10px transparent;
  }
}

@media (prefers-reduced-motion: reduce) {
  .btn.ui-nudge {
    animation: none;
  }
}
</style>

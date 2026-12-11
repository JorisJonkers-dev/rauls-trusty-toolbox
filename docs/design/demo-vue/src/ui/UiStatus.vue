<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's status (approved B): one icon per meaning plus a label. No label: the icon alone (leading status icon),
     and the title says it. kind: ok | warn | err | fail | info | off | run | wait | lock | hand | dl | dling (downloading: the arrow moves) | ready. -->
<script setup lang="ts">
import { computed } from 'vue'
import UiIcon from './UiIcon.vue'

const p = withDefaults(defineProps<{ kind?: string | undefined; label?: string | undefined; title?: string | undefined; size?: number | undefined }>(), { kind: 'off', label: '', size: 16 })
const ST: Record<string, [string, string]> = {
  ok: ['ok', 'okc'],
  warn: ['warn', 'warnc'],
  fail: ['err', 'errc'],
  err: ['err', 'errc'],
  info: ['info', 'infoc'],
  off: ['off', 'muted'],
  run: ['refresh', 'accc'],
  wait: ['off', 'muted'],
  lock: ['lock', 'muted'],
  hand: ['hand', 'warnc'],
  dl: ['dl', 'muted'],
  dling: ['dl', 'accc'],
  ready: ['box', 'accc'],
}
const look = computed((): [string, string] => ST[p.kind] ?? ['off', 'muted'])
</script>

<template>
  <span
    class="stt" :class="[look[1], { iconly: !label }]" :role="label ? undefined : 'img'"
    :aria-label="label ? undefined : (title || kind)" :title="title"
  >
    <UiIcon :name="look[0]" :size="size" :cls="kind === 'run' ? 'spin' : kind === 'dling' ? 'ui-dlmove' : ''" /><span v-if="label">{{ label }}</span>
  </span>
</template>

<style>
/* downloading: the arrow drops and comes back, like a file coming in */
.ui-dlmove {
  animation: ui-dlmove 1s ease-in-out infinite;
}

@keyframes ui-dlmove {
  0% {
    transform: translateY(-3px);
    opacity: 0.35;
  }

  45% {
    transform: none;
    opacity: 1;
  }

  100% {
    transform: translateY(2px);
    opacity: 0.35;
  }
}

@media (prefers-reduced-motion: reduce) {
  .ui-dlmove {
    animation: none;
  }
}
</style>

<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The Setup wizard's Back and Next: right under the step, at the step's width, not in a bar at the bottom of the
     window. #back sits on the left, #default (Next, its main button 42px tall) on the right, with #extra and why (what Next waits
     for) before it. -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

defineProps<{ why?: string | undefined }>()
</script>

<template>
  <nav class="wiznav" aria-label="Setup actions">
    <template v-if="$slots.back"><slot name="back" /><span class="wsp" /></template>
    <slot name="extra" /><span v-if="why" class="wwhy" role="status"><UiIcon name="info" :size="14" />{{ why }}</span><slot />
  </nav>
</template>

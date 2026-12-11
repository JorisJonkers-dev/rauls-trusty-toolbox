<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The Setup wizard's Back and Next: right under the step, at the step's width, not in a bar at the bottom of the
     window. #back sits on the left, #default (Next, its main button 42px tall) on the right, with #extra before it. -->
<script setup lang="ts">
import { provideButtonScope } from './context'

provideButtonScope('wiznav')
</script>

<template>
  <nav class="wiznav" aria-label="Setup actions">
    <template v-if="$slots.back"><slot name="back" /><span class="wsp" /></template>
    <slot name="extra" /><slot />
  </nav>
</template>

<style>
/* the Back and Next of a step: Back at the left, the rest at the right, the last one (Next) a little larger */
.wiznav {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-top: 16px;

  .wsp {
    flex: 1;
  }

  /* in the actions of a dialog it fills the row */
  .cca > & {
    flex: 1;
    margin-top: 0;
  }
}
</style>

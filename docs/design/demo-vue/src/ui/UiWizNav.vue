<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The Setup wizard's Back and Next: right under the step, at the step's width, not in a bar at the bottom of the
     window. #back sits on the left, #default (Next, its main button 42px tall) on the right, with #extra before it. -->
<template>
  <nav class="wiznav" aria-label="Setup actions">
    <template v-if="$slots.back"><slot name="back" /><span class="wsp" /></template>
    <slot name="extra" /><slot />
  </nav>
</template>

<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Draws nothing: it only tells the buttons in its slot where they sit (see context.ts). Used where one slot of a component
     needs a scope and the rest of the component does not. -->
<script setup lang="ts">
import type { ButtonScope } from '../context'
import { provideButtonScope } from '../context'

const props = defineProps<{ scope: ButtonScope }>()
provideButtonScope(() => props.scope)
</script>

<template>
  <slot />
</template>

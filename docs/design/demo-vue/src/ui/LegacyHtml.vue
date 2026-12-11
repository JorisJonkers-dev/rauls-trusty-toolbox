<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A part not yet ported: legacy HTML, merged into the DOM with the legacy morph so focus, inputs and animations survive.
     The ui-html class (display:contents) keeps the legacy layout (its parts are grid items of #app). -->
<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'
import { G } from '../bridge'

const props = withDefaults(defineProps<{ html?: string | undefined }>(), { html: '' })
const el = ref<HTMLElement | null>(null)
function apply(): void {
  if (!el.value) return
  const t = document.createElement('div')
  t.innerHTML = props.html
  G.morph(el.value, t)
}
onMounted(apply)
watch(() => props.html, apply, { flush: 'post' })
</script>

<template>
<div ref="el" class="legacy ui-html" />
</template>

<style>
/* its parts are grid items of #app, so the wrapper adds no box */
.ui-html {
  display: contents;
}
</style>

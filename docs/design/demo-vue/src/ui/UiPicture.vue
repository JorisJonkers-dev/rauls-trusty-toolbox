<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A location picture (16:9): the drawn scene for a kind of place, shaped by the profile's look, its trees and the LOD
     quality; the caption under it. No game art. -->
<script setup lang="ts">
import type { SceneOpts } from './art'
import { computed } from 'vue'
import { scene } from './art'

const p = defineProps<SceneOpts & { caption?: string | undefined }>()
const svg = computed(() => scene(p))
</script>

<template>
  <figure class="ui-pic">
    <!-- eslint-disable-next-line vue/no-v-html -- the drawing is built from fixed shapes, no outside text but the escaped label -->
    <div class="ui-pic-art" v-html="svg" />
    <figcaption v-if="caption" class="muted">{{ caption }}</figcaption>
  </figure>
</template>

<style>
.ui-pic {
  margin: 0;
  display: grid;
  gap: 6px;

  .ui-pic-art {
    aspect-ratio: 16 / 9;
    border-radius: var(--ui-r-row);
    overflow: hidden;

    svg {
      width: 100%;
      height: 100%;
      display: block;
    }
  }
}
</style>

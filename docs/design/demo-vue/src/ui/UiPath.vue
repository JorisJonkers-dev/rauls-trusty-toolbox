<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's path: cut in the middle, so the start and the folder name stay visible; the full path on hover. -->
<script setup lang="ts">
import { computed } from 'vue'

const p = defineProps<{ path: string }>()
const cut = computed(() => {
  const s = p.path
  const i = Math.max(s.lastIndexOf('\\', s.length - 2), s.lastIndexOf('/', s.length - 2))
  const j = Math.max(i, s.length - 26)
  return [
    s.slice(0, j),
    s.slice(j),
  ]
})
</script>

<template>
  <span class="pmid" :title="path"><span class="ph">{{ cut[0] }}</span><span class="pt">{{ cut[1] }}</span></span>
</template>

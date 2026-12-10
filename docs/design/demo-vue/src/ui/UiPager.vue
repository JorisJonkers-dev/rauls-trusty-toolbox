<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's paginator: 10 per page by default; nothing when one page holds everything. The page slices its rows with
     pageOf(id, total) from the bridge. -->
<script setup lang="ts">
import { computed } from 'vue'
import { G, tick } from '../bridge'

const p = defineProps<{ id: string; total: number }>()
const html = computed(() => {
  tick()
  return G.pager(p.id, p.total).html
})
</script>

<template>
<div v-if="html" class="ui-html" v-html="html" />
</template>

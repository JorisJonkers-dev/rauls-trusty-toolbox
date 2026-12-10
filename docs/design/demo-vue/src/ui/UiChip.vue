<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The count chip in its fixed slot: "X of Y verb", or a plain number. Green when all, orange with warn, red with err. -->
<script setup lang="ts">
import { computed } from 'vue'
import { G } from '../bridge'

const props = defineProps<{
  x?: number
  of?: number
  verb?: string
  n?: number | string
  warn?: boolean
  err?: boolean
  title?: string
}>()
const html = computed(() => props.of !== undefined
  ? G.cntOf(props.x ?? 0, props.of, props.verb ?? '', {
      warn: props.warn,
      err: props.err,
      ...(props.title
        ? { title: props.title }
        : {}),
    })
  : G.cnt(String(props.n ?? '')))
</script>

<template>
<span class="ui-chip" v-html="html" />
</template>

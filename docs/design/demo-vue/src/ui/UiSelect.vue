<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The one drop-down (approved B, hsel). set(value) runs on a pick. -->
<script setup lang="ts">
import { computed } from 'vue'
import { G, tick } from '../bridge'

const props = withDefaults(defineProps<{
  id: string
  opts: string[]
  value: string
  set: (v: string) => void
  label: string
  dis?: boolean | undefined
}>(), { dis: false })
const html = computed(() => {
  tick()
  return G.hsel(props.id, props.opts, props.value, (v) => {
    props.set(v)
    G.render()
  }, props.label, props.dis)
})
</script>

<template>
<span class="ui-sel" v-html="html" />
</template>

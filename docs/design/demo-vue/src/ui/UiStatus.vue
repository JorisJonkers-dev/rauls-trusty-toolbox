<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A state: icon and text (approved B). kind: ok | warn | err | info | off | run | wait | lock | hand | dl | ready.
     No label: the icon alone, and the title says it. -->
<script setup lang="ts">
import { computed } from 'vue'
import { G } from '../bridge'

const props = withDefaults(defineProps<{ kind?: string; label?: string; title?: string }>(), { kind: 'off', label: '' })
const html = computed(() => G.status(props.kind, props.label, props.title
  ? { title: props.title }
  : {}))
</script>

<template>
<span class="ui-st" v-html="html" />
</template>

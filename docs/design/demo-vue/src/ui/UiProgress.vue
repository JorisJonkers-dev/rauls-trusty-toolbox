<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A plain bar, 0..1. tone: '' | warn | err | ind (moving, no known end). -->
<script setup lang="ts">
import { computed } from 'vue'
import { G } from '../bridge'

const props = withDefaults(defineProps<{ p?: number; tone?: string }>(), { p: 0, tone: '' })
const html = computed(() => G.pbar(props.p, props.tone))
</script>

<template>
<div class="ui-bar" v-html="html" />
</template>

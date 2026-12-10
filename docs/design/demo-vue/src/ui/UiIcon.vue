<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- One icon from the shared icon set. -->
<script setup lang="ts">
import { computed } from 'vue'
import { G } from '../bridge'

const props = withDefaults(defineProps<{ name: string; size?: number | undefined; cls?: string | undefined }>(), { size: 18, cls: '' })
const svg = computed(() => G.ic(props.name, props.size, props.cls))
</script>

<template>
<span class="ui-ic" aria-hidden="true" v-html="svg" />
</template>

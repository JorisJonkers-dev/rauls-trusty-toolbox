<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's tag: a quiet label without a state (Latest, Current, Bundle). A state is a UiStatus, not a tag. -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

withDefaults(defineProps<{ label: string; tone?: '' | 'acc' | 'ok' | 'info' | 'warn' | 'err' | undefined; icon?: string | undefined }>(), { tone: '' })
</script>

<template>
<span class="tag" :class="tone"><UiIcon v-if="icon" :name="icon" :size="14" />{{ label }}</span>
</template>

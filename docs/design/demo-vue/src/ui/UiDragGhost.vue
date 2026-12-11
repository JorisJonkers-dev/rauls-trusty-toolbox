<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- What follows the pointer while a row is dragged: the handle, the name and a tag (Moving). x and y are where the
     pointer is, in the window's own pixels. -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'
import UiTag from './UiTag.vue'

defineProps<{ x: number; y: number; label: string; tag: string; mono?: boolean | undefined }>()
</script>

<template>
  <div class="dghost" :style="{ left: `${x + 12}px`, top: `${y - 18}px` }">
    <UiIcon name="grip" :size="16" /><b :class="{ mono }">{{ label }}</b><UiTag :label="tag" tone="acc" />
  </div>
</template>

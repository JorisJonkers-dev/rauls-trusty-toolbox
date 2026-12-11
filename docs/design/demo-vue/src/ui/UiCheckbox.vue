<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The one checkbox. v-model: true | false | 'mixed'; a click on mixed ticks it. -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

defineProps<{ label: string; dis?: boolean | undefined }>()
const on = defineModel<boolean | 'mixed' | undefined>({ default: false })
</script>

<template>
  <button
    type="button" class="cb" :class="{ mixed: on === 'mixed' }" role="checkbox" :aria-checked="on === 'mixed' ? 'mixed' : on"
    :aria-label="label" :disabled="dis" @click="on = on !== true"
  >
    <span v-if="on === 'mixed'" class="dash" /><UiIcon v-else-if="on" name="check" :size="15" />
  </button>
</template>

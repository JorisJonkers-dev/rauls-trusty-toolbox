<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's checkbox. on: true | false | 'mixed'. -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

withDefaults(defineProps<{ on?: boolean | 'mixed' | undefined; act: string; arg?: string | number | undefined; label: string }>(), { on: false, arg: '' })
</script>

<template>
  <button
    type="button" class="cb" :class="{ mixed: on === 'mixed' }" role="checkbox" :aria-checked="on === 'mixed' ? 'mixed' : !!on"
    :data-act="act" :data-arg="arg" :data-k="`${act}:${arg}`" :aria-label="label"
  >
    <span v-if="on === 'mixed'" class="dash" /><UiIcon v-else-if="on" name="check" :size="15" />
  </button>
</template>

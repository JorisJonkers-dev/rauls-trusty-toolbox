<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The one text field: 36px, rounded 6px, an icon on the left, the placeholder says what goes in.
     input: the legacy IN handler (data-in) that gets the value. The value is not bound, so typing never redraws the field. -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

withDefaults(defineProps<{
  id?: string
  ph: string
  label?: string
  icon?: string
  type?: string
  input: string
  k: string
  value?: string
  width?: string
}>(), { type: 'text', width: '280px' })
</script>

<template>
  <span class="ui-field" :style="{ width }">
    <UiIcon v-if="icon" :name="icon" :size="16" />
    <input
      :id="id" :type="type" :placeholder="ph" :aria-label="label || ph" :data-in="input" :data-k="k" :value="value"
      autocomplete="off" spellcheck="false"
    >
  </span>
</template>

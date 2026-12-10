<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's text field: the label sits inside, where a placeholder would be while empty, and moves small to the top
     once focused or filled. One line of hint or error under it. icon on the left; #trail holds trailing buttons.
     input: the legacy IN handler (data-in) that gets the value. The value is not bound, so typing never redraws it. -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

withDefaults(defineProps<{
  id: string
  label: string
  value?: string | undefined
  type?: string | undefined
  hint?: string | undefined
  error?: string | undefined
  icon?: string | undefined
  dis?: boolean | undefined
  ro?: boolean | undefined
  mono?: boolean | undefined
  input?: string | undefined
  k?: string | undefined
}>(), { value: '', type: 'text' })
</script>

<template>
  <div class="fldw">
    <div class="fld" :class="{ bad: !!error, dis, hasi: !!icon, hast: !!$slots.trail }">
      <span v-if="icon" class="fi"><UiIcon :name="icon" /></span>
      <div class="fb">
        <input
          :id="id" class="fin" :class="{ mono }" :type="type" placeholder=" " :value="value" autocomplete="off"
          spellcheck="false" :disabled="dis" :readonly="ro" :aria-invalid="error ? true : undefined"
          :aria-describedby="hint || error ? `${id}-h` : undefined" :data-in="input" :data-k="k"
        >
        <label :for="id">{{ label }}</label>
      </div>
      <span v-if="$slots.trail" class="ft"><slot name="trail" /></span>
    </div>
    <div v-if="hint || error" :id="`${id}-h`" class="fh" :class="{ err: !!error }" :role="error ? 'alert' : undefined">{{ error || hint }}</div>
  </div>
</template>

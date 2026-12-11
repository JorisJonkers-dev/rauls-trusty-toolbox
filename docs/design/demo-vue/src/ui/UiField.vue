<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's text field: the label sits inside, where a placeholder would be while empty, and moves small to the top
     once focused or filled. One line of hint or error under it. icon on the left; #trail holds trailing buttons.
     v-model holds the text; Enter emits enter; reveal adds the eye that shows a password. -->
<script setup lang="ts">
import { ref } from 'vue'
import UiIcon from './UiIcon.vue'

withDefaults(defineProps<{
  id: string
  label: string
  type?: string | undefined
  hint?: string | undefined
  error?: string | undefined
  icon?: string | undefined
  dis?: boolean | undefined
  ro?: boolean | undefined
  mono?: boolean | undefined
  reveal?: boolean | undefined
  /* compact: 36px high, in a row; the label shows as the placeholder */
  compact?: boolean | undefined
}>(), { type: 'text' })
const emit = defineEmits<{ enter: []; blur: [] }>()
const value = defineModel<string | undefined>({ default: '' })
const shown = ref(false)
</script>

<template>
  <div class="fldw" :class="{ nxf: compact }">
    <div class="fld" :class="{ bad: !!error, dis, hasi: !!icon || !!$slots.lead, hast: !!$slots.trail || reveal }">
      <span v-if="icon || $slots.lead" class="fi"><slot name="lead"><UiIcon v-if="icon" :name="icon" /></slot></span>
      <div class="fb">
        <input
          :id="id" v-model="value" class="fin" :class="{ mono }" :type="type === 'password' && shown ? 'text' : type"
          :placeholder="compact ? label : ' '" autocomplete="off"
          spellcheck="false" :disabled="dis" :readonly="ro" :aria-invalid="error ? true : undefined"
          :aria-describedby="hint || error ? `${id}-h` : undefined" @keydown.enter="emit('enter')"
          @blur="emit('blur')"
        >
        <label :for="id">{{ label }}</label>
      </div>
      <span v-if="$slots.trail || reveal" class="ft">
        <slot name="trail" />
        <button v-if="reveal" type="button" class="btn ghost icon sm" title="Show or hide the key" @click="shown = !shown"><UiIcon name="eye" /></button>
      </span>
    </div>
    <div v-if="hint || error" :id="`${id}-h`" class="fh" :class="{ err: !!error }" :role="error ? 'alert' : undefined">{{ error || hint }}</div>
  </div>
</template>

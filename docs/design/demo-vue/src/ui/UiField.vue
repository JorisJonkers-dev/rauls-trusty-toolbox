<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's text field: the label sits inside, where a placeholder would be while empty, and moves small to the top
     once focused or filled. One line of hint or error under it. icon on the left; #trail holds trailing buttons.
     v-model holds the text; Enter emits enter; reveal adds the eye that shows a password. -->
<script setup lang="ts">
import { inject, ref } from 'vue'
import { PLACE, toValue } from './context'
import UiButton from './UiButton.vue'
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
  /* narrow: a compact short field for a number (120px wide), with unit as a muted word after it; min and step are those of a number field */
  narrow?: boolean | undefined
  unit?: string | undefined
  min?: number | undefined
  /* k: the focus key a page can ask to focus after it renders (data-k) */
  k?: string | undefined
  step?: number | undefined
  /* max: the most characters */
  max?: number | undefined
}>(), { type: 'text' })
const emit = defineEmits<{ enter: []; blur: [] }>()
const value = defineModel<string | undefined>({ default: '' })
const shown = ref(false)
/* in the actions of a list row the field takes the room that is left */
const where = inject(PLACE, undefined)
/* the text as typed, always a string: a number field does not turn it into a number */
function typed(ev: Event): void {
  if (ev.target instanceof HTMLInputElement) value.value = ev.target.value
}
</script>

<template>
  <div class="fldw" :class="{ 'nxf': compact || narrow, 'ui-narrow': narrow, 'ui-fldw-in-row': ['row', 'row-open'].includes(toValue(where) ?? '') }">
    <div class="fld" :class="{ bad: !!error, dis, hasi: !!icon || !!$slots.lead, hast: !!$slots.trail || reveal || !!unit }">
      <span v-if="icon || $slots.lead" class="fi"><slot name="lead"><UiIcon v-if="icon" :name="icon" /></slot></span>
      <div class="fb">
        <input
          :id="id" :value="value" class="fin" :class="{ mono }" :type="type === 'password' && shown ? 'text' : type"
          :placeholder="compact || narrow ? label : ' '" autocomplete="off"
          spellcheck="false" :disabled="dis" :readonly="ro" :min="min" :step="step" :maxlength="max" :data-k="k" :aria-invalid="error ? true : undefined"
          :aria-describedby="hint || error ? `${id}-h` : undefined" @input="typed" @keydown.enter="emit('enter')"
          @blur="emit('blur')"
        >
        <label :for="id">{{ label }}</label>
      </div>
      <span v-if="$slots.trail || reveal || unit" class="ft">
        <span v-if="unit" class="muted ui-unit">{{ unit }}</span>
        <slot name="trail" />
        <UiButton v-if="reveal" kind="ghost" sm icon="eye" title="Show or hide the key" @click="shown = !shown" />
      </span>
    </div>
    <div v-if="hint || error" :id="`${id}-h`" class="fh" :class="{ err: !!error }" :role="error ? 'alert' : undefined">{{ error || hint }}</div>
  </div>
</template>

<style>
/* a field in the actions column of a row takes the room that is left */
.fldw.ui-fldw-in-row {
  flex: 1;
  min-width: 0;
  margin: 0;
}

/* a short number field: the label is the placeholder, the unit follows the digits */
.fldw.ui-narrow {
  width: 120px;
}

.ui-unit {
  padding-right: var(--ui-gap-m);
  white-space: nowrap;
}
</style>

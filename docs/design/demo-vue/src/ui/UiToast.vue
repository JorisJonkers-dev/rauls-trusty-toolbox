<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's toast: an icon, the text, its actions (#actions) and the dismiss button, which emits close. bad: the
     error look; snack: the larger note with its own actions (Not tested yet); job: a running job (its name in label), with
     the button to its page in #actions and no dismiss button. Toasts stack in UiToasts at the bottom of the window.
     tid: the toast's identity; the demo pauses the timer of the toast under the pointer by it. -->
<script setup lang="ts">
import { provideButtonScope } from './context'
import UiButton from './UiButton.vue'
import UiIcon from './UiIcon.vue'

withDefaults(defineProps<{
  text: string
  icon?: string | undefined
  bad?: boolean | undefined
  snack?: boolean | undefined
  job?: boolean | undefined
  label?: string | undefined
  tid?: string | undefined
}>(), { icon: 'info' })

const emit = defineEmits<{ close: [] }>()

provideButtonScope('toast')
</script>

<template>
  <div
    class="toast" :class="{ snack, job }" :role="job ? 'group' : snack ? 'note' : 'status'"
    :aria-live="job ? 'off' : undefined" :aria-label="job ? `Running: ${label ?? text}` : undefined" :data-key="tid"
  >
    <span class="bi" :class="{ bad }"><UiIcon :name="bad ? 'err' : icon" :size="16" /></span>
    <span class="bt">{{ text }}</span>
    <div v-if="snack && $slots.actions" class="ba"><slot name="actions" /></div>
    <slot v-else name="actions" />
    <UiButton v-if="!job" kind="ghost" icon="x" title="Dismiss" @click="emit('close')" />
  </div>
</template>

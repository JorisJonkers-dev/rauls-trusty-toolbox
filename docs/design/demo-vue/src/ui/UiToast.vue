<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's toast: an icon, the text, its actions (#actions) and the dismiss button, which emits close. bad: the
     error look; snack: the larger note with its own actions (Not tested yet). Toasts stack in UiToasts at the bottom of the window. -->
<script setup lang="ts">
import UiButton from './UiButton.vue'
import UiIcon from './UiIcon.vue'

withDefaults(defineProps<{ text: string; icon?: string | undefined; bad?: boolean | undefined; snack?: boolean | undefined }>(), { icon: 'info' })
const emit = defineEmits<{ close: [] }>()
</script>

<template>
  <div class="toast" :class="{ snack }" :role="snack ? 'note' : 'status'">
    <span class="bi" :class="{ bad }"><UiIcon :name="bad ? 'err' : icon" :size="16" /></span>
    <span class="bt">{{ text }}</span>
    <div v-if="snack && $slots.actions" class="ba"><slot name="actions" /></div>
    <slot v-else name="actions" />
    <UiButton kind="ghost" icon="x" title="Dismiss" @click="emit('close')" />
  </div>
</template>

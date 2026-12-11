<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's toast: an icon, the text, its actions (#actions) and the dismiss button. bad: the error look.
     Toasts stack in UiToasts at the bottom of the window. -->
<script setup lang="ts">
import UiButton from './UiButton.vue'
import UiIcon from './UiIcon.vue'

withDefaults(defineProps<{
  text: string
  icon?: string | undefined
  bad?: boolean | undefined
  closeAct?: string | undefined
  closeArg?: string | undefined
}>(), { icon: 'info', closeAct: 'toastX', closeArg: '' })
</script>

<template>
  <div class="toast" role="status">
    <span class="bi" :class="{ bad }"><UiIcon :name="bad ? 'err' : icon" :size="16" /></span>
    <span class="bt">{{ text }}</span>
    <slot name="actions" />
    <UiButton kind="ghost" icon="x" :act="closeAct" :arg="closeArg" title="Dismiss" />
  </div>
</template>

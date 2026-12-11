<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's dialog: the scrim, then the box with its title, its body (#default) and its buttons (#actions),
     right-aligned. size: '' (small: confirm, name, key), 'wide' (a list), 'xl' (the catalog). A click on the scrim and
     Escape emit close; focus moves into the dialog when it opens and back when it closes. -->
<script setup lang="ts">
import { nextTick, onBeforeUnmount, onMounted, ref, useId } from 'vue'
import UiIcon from './UiIcon.vue'

withDefaults(defineProps<{ title: string; size?: '' | 'wide' | 'xl' | undefined; chip?: string | undefined; closable?: boolean | undefined }>(), { size: '' })
const emit = defineEmits<{ close: [] }>()
const id = useId()
const box = ref<HTMLElement | null>(null)
const back = document.activeElement
function key(ev: KeyboardEvent): void {
  if (ev.key === 'Escape') {
    ev.stopPropagation()
    emit('close')
  }
}
onMounted(() => {
  document.addEventListener('keydown', key, true)
  /* first match in this order: the chosen row, a field, the main action, then the dialog itself */
  nextTick(() => {
    const el = ['[aria-checked=true]', 'input', '.btn.primary:not(:disabled)'].map((q) => box.value?.querySelector<HTMLElement>(q)).find(Boolean)
    ;(el ?? box.value)?.focus()
  })
})
onBeforeUnmount(() => {
  document.removeEventListener('keydown', key, true)
  if (back instanceof HTMLElement) back.focus()
})
</script>

<template>
  <div class="scrim" @click.self="emit('close')">
    <div
      ref="box" class="dlg" :class="{ wide: size === 'wide' || size === 'xl', xl: size === 'xl' }" role="dialog"
      aria-modal="true" :aria-labelledby="id" tabindex="-1"
    >
      <div v-if="chip || closable" class="ui-dlgh">
        <h2 :id="id">{{ title }}</h2><span v-if="chip" class="tchip">{{ chip }}</span><span class="tsp" />
        <button v-if="closable" type="button" class="btn ghost icon" title="Close, resume later" aria-label="Close" @click="emit('close')"><UiIcon name="x" /></button>
      </div>
      <h2 v-else :id="id">{{ title }}</h2>
      <slot />
      <div v-if="$slots.actions" class="cca"><slot name="actions" /></div>
    </div>
  </div>
</template>

<style>
.ui-dlgh {
  display: flex;
  align-items: center;
  gap: var(--ui-gap-l);
  margin-bottom: 10px;

  h2 {
    margin: 0;
  }
}
</style>

<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Big choice cards, two a row, all the same height: icon and title (a tag on the right), one line on what it is,
     and a meta line under it. One is chosen (accent ring and tint, like the pick list). v-model is the chosen id. -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

export interface PickCard {
  id: string
  icon: string
  title: string
  text: string
  meta?: string | undefined
  tag?: string | undefined
}
defineProps<{ cards: PickCard[]; label: string; cols?: number | undefined }>()
const emit = defineEmits<{ pick: [id: string] }>()
const sel = defineModel<string | null>({ required: true })
function choose(id: string): void {
  sel.value = id
  emit('pick', id)
}
</script>

<template>
  <div class="pcards ui-pcards" role="radiogroup" :aria-label="label" :style="cols ? { gridTemplateColumns: `repeat(${cols},minmax(0,1fr))` } : undefined">
    <button
      v-for="c in cards" :key="c.id" type="button" class="pcard" role="radio" :aria-checked="sel === c.id"
      :data-k="`wizProf:${c.id}`" @click="choose(c.id)"
    >
      <span class="pt"><UiIcon :name="c.icon" :size="18" />{{ c.title }}<span v-if="c.tag" class="tag ok ui-pcard-tag"><UiIcon name="shield" :size="12" />{{ c.tag }}</span></span>
      <span class="pd">{{ c.text }}</span>
      <span v-if="c.meta !== undefined" class="muted ui-pcard-meta">{{ c.meta }}</span>
    </button>
  </div>
</template>

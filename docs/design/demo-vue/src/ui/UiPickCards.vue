<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Big choice cards, two a row, all the same height: icon and title (a tag on the right), one line on what it is,
     and a meta line under it (parts joined by a dot; a part may carry a tone: ok, warn or err). One is chosen (accent ring and tint, like the pick list). v-model is the chosen id. -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

export interface PickCard {
  id: string
  icon: string
  title: string
  text: string
  meta?: (string | [text: string, tone: 'ok' | 'warn' | 'err'])[] | undefined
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
      <span v-if="c.meta?.length" class="muted ui-pcard-meta">
        <template v-for="(m, i) in c.meta" :key="i"><template v-if="i"> · </template><span v-if="Array.isArray(m)" :class="`${m[1]}c`">{{ m[0] }}</span><template v-else>{{ m }}</template></template>
      </span>
    </button>
  </div>
</template>

<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Big choice cards, two a row, all the same height: icon and title (a tag on the right), one line on what it is,
     and a meta line under it (parts joined by a dot; a part may carry a tone: ok, warn or err). One is chosen (accent ring and tint, like the pick list). v-model is the chosen id. -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'
import UiTag from './UiTag.vue'

export interface PickCard {
  id: string
  icon: string
  title: string
  text: string
  meta?: (string | [text: string, tone: 'ok' | 'warn' | 'err'])[] | undefined
  tag?: string | undefined
}
/* divided: a line and room above, for a list after another in a card */
defineProps<{ cards: PickCard[]; label: string; cols?: number | undefined; divided?: boolean | undefined }>()
const emit = defineEmits<{ pick: [id: string] }>()
const sel = defineModel<string | null>({ required: true })
function choose(id: string): void {
  sel.value = id
  emit('pick', id)
}
</script>

<template>
  <div class="ui-pcards" :class="{ 'ui-pcards-divided': divided }" role="radiogroup" :aria-label="label" :style="cols ? { gridTemplateColumns: `repeat(${cols},minmax(0,1fr))` } : undefined">
    <button
      v-for="c in cards" :key="c.id" type="button" class="ui-pcard" role="radio" :aria-checked="sel === c.id"
      :data-k="`wizProf:${c.id}`" @click="choose(c.id)"
    >
      <span class="ui-pcard-t"><UiIcon :name="c.icon" :size="18" />{{ c.title }}<UiTag v-if="c.tag" :label="c.tag" tone="ok" icon="shield" :icon-size="12" class="ui-pcard-tag" /></span>
      <span class="ui-pcard-d">{{ c.text }}</span>
      <span v-if="c.meta?.length" class="ui-pcard-meta">
        <template v-for="(m, i) in c.meta" :key="i"><template v-if="i"> · </template><span v-if="Array.isArray(m)" :class="`ui-pcard-m-${m[1]}`">{{ m[0] }}</span><template v-else>{{ m }}</template></template>
      </span>
    </button>
  </div>
</template>

<style>
.ui-pcards {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  grid-auto-rows: 1fr;
  gap: 10px;

  &.ui-pcards-divided {
    margin-top: var(--ui-gap-s);
    padding-top: var(--ui-pad-card);
    border-top: 1px solid var(--line);
  }
}

.ui-pcard {
  display: flex;
  flex-direction: column;
  gap: var(--ui-gap-s);
  align-items: stretch;
  padding: var(--ui-gap-l) var(--ui-pad-card);
  border: 1px solid transparent;
  border-radius: var(--ui-r-card);
  background: var(--raise2);
  text-align: left;

  &:hover {
    background: var(--hover);
  }

  &[aria-checked="true"] {
    border-color: var(--ui-tint-line);
    background: var(--ui-tint);
    box-shadow: inset 0 0 0 2px var(--accent);

    .ui-pcard-t svg:first-child {
      color: var(--accent);
    }
  }

  &:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }
}

.ui-pcard-t {
  display: flex;
  align-items: center;
  gap: var(--ui-gap-m);
  font-size: 1.05rem;
  font-weight: 700;
}

.ui-pcard-d {
  color: var(--muted);
  font-size: 0.9rem;
}

.ui-pcard-meta {
  margin-top: auto;
  color: var(--muted);
  font-size: 0.85rem;
}

.ui-pcard-tag {
  display: inline-flex;
  align-items: center;
  gap: var(--ui-gap-s);
  margin-left: auto;
  font-size: 0.75rem;
  white-space: nowrap;
}

.ui-pcard-m-ok {
  color: var(--ok);
}

.ui-pcard-m-warn {
  color: var(--warn);
}

.ui-pcard-m-err {
  color: var(--err);
}

.ui-pcard-m-info {
  color: var(--muted);
}

.ui-pcard-m-acc {
  color: var(--accent);
}
</style>

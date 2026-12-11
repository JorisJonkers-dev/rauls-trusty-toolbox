<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The choice cards (copts): one radio per option, each a bold line and a muted line under it. v-model is the value.
     multi: the options are checkboxes and v-model:ticked is the list of the ticked values. marks: a tag after the title, a
     note under the text, or a lock (the option cannot be changed) for an option by its value. cols: cards side by side. -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'
import UiTag from './UiTag.vue'

interface Mark { tag?: string | undefined; note?: string | undefined; lock?: boolean | undefined }
const p = defineProps<{
  opts: [value: string, title: string, text: string][]
  label: string
  multi?: boolean | undefined
  marks?: Record<string, Mark | undefined> | undefined
  cols?: number | undefined
}>()
const value = defineModel<string>({ default: '' })
const ticked = defineModel<string[]>('ticked', {
  default: () => [],
})
function on(v: string): boolean {
  return p.multi
    ? ticked.value.includes(v)
    : value.value === v
}
function pick(v: string): void {
  if (p.marks?.[v]?.lock) return
  if (!p.multi) {
    value.value = v
  } else {
    ticked.value = ticked.value.includes(v)
      ? ticked.value.filter((x) => x !== v)
      : [...ticked.value, v]
  }
}
</script>

<template>
  <div
    class="ui-copts" :class="{ 'ui-copts-cols': cols }" :role="multi ? 'group' : 'radiogroup'" :aria-label="label"
    :style="cols ? { gridTemplateColumns: `repeat(${cols},minmax(0,1fr))` } : undefined"
  >
    <button
      v-for="[v, t, x] in opts" :key="v" type="button" class="ui-copt" :class="{ 'ui-lock': marks?.[v]?.lock }"
      :role="multi ? 'checkbox' : 'radio'" :aria-checked="on(v)" :aria-disabled="marks?.[v]?.lock || undefined"
      :data-k="`opt:${v}`" @click="pick(v)"
    >
      <span v-if="multi" class="ui-copt-cb" aria-hidden="true"><UiIcon v-if="on(v)" name="check" :size="14" /></span>
      <span v-else class="ui-copt-rd" aria-hidden="true" />
      <span>
        <span class="ui-copt-t"><b>{{ t }}</b><UiTag v-if="marks?.[v]?.tag" tone="acc" :label="marks[v]?.tag ?? ''" /></span>
        <span class="ui-copt-x">{{ x }}</span>
        <span v-if="marks?.[v]?.note" class="ui-copt-x ui-copt-n"><UiIcon v-if="marks[v]?.lock" name="lock" :size="14" />{{ marks[v]?.note }}</span>
      </span>
    </button>
  </div>
</template>

<style>
/* the options of a choice, one under the other (cols: cards side by side) */
.ui-copts {
  display: flex;
  flex-direction: column;
  gap: var(--ui-gap-m);
  margin: var(--ui-gap-s) 0 var(--ui-gap-m);

  &.ui-copts-cols {
    display: grid;
  }
}

.ui-copt {
  display: flex;
  align-items: flex-start;
  gap: var(--ui-gap-l);
  padding: var(--ui-gap-l) var(--ui-pad-card);
  border: 1px solid var(--line);
  border-radius: var(--ui-r-card);
  background: var(--raise2);
  color: var(--text);
  font: inherit;
  text-align: left;

  &:hover {
    background: var(--hover);
  }

  &[aria-checked="true"] {
    border-color: var(--accent);
    background: var(--ui-tint-choice);
  }

  > span:last-child {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  &.ui-lock {
    cursor: default;
    opacity: 0.7;
  }
}

.ui-copt-x {
  color: var(--muted);
  font-size: 0.85rem;
}

/* the round mark of a one-of option */
.ui-copt-rd {
  flex: none;
  width: 16px;
  height: 16px;
  margin-top: 2px;
  border: 2px solid var(--muted);
  border-radius: 50%;

  .ui-copt[aria-checked="true"] > & {
    border-color: var(--accent);
    background: var(--accent);
    box-shadow: inset 0 0 0 3px var(--raise2);
  }
}

/* the checkbox of a many-of choice */
.ui-copt-cb {
  display: inline-flex;
  flex: none;
  align-items: center;
  justify-content: center;
  width: 16px;
  height: 16px;
  margin-top: 2px;
  border: 2px solid var(--muted);
  border-radius: var(--ui-r-row);

  .ui-copt[aria-checked="true"] > & {
    border-color: var(--accent);
    background: var(--accent);
    color: var(--raise2);
  }
}

.ui-copt-t {
  display: flex;
  align-items: center;
  gap: var(--ui-gap-m);
}

.ui-copt-n {
  display: flex;
  align-items: center;
  gap: var(--ui-gap-s);
}
</style>

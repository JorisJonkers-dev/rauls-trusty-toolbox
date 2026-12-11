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
    class="copts" :class="{ 'ui-copts-cols': cols }" :role="multi ? 'group' : 'radiogroup'" :aria-label="label"
    :style="cols ? { gridTemplateColumns: `repeat(${cols},minmax(0,1fr))` } : undefined"
  >
    <button
      v-for="[v, t, x] in opts" :key="v" type="button" class="copt" :class="{ 'ui-lock': marks?.[v]?.lock }"
      :role="multi ? 'checkbox' : 'radio'" :aria-checked="on(v)" :aria-disabled="marks?.[v]?.lock || undefined"
      :data-k="`opt:${v}`" @click="pick(v)"
    >
      <span v-if="multi" class="ui-copt-cb" aria-hidden="true"><UiIcon v-if="on(v)" name="check" :size="14" /></span>
      <span v-else class="rd" aria-hidden="true" />
      <span>
        <span class="ui-copt-t"><b>{{ t }}</b><UiTag v-if="marks?.[v]?.tag" tone="acc" :label="marks[v]?.tag ?? ''" /></span>
        <span class="muted">{{ x }}</span>
        <span v-if="marks?.[v]?.note" class="muted ui-copt-n"><UiIcon v-if="marks[v]?.lock" name="lock" :size="14" />{{ marks[v]?.note }}</span>
      </span>
    </button>
  </div>
</template>

<style>
/* the checkbox of a many-of choice, the tag and the note of an option, the locked option, cards side by side */
.copts.ui-copts-cols {
  display: grid;
  gap: var(--ui-gap-m);
}

.copt .ui-copt-cb {
  width: 16px;
  height: 16px;
  flex: none;
  margin-top: 2px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border-radius: var(--ui-r-row);
  border: 2px solid var(--muted);
}

.copt[aria-checked="true"] .ui-copt-cb {
  border-color: var(--accent);
  background: var(--accent);
  color: var(--raise2);
}

.copt .ui-copt-t {
  display: flex;
  align-items: center;
  gap: var(--ui-gap-m);
}

.copt .ui-copt-n {
  display: flex;
  align-items: center;
  gap: var(--ui-gap-s);
}

.copt.ui-lock {
  opacity: 0.7;
  cursor: default;
}
</style>

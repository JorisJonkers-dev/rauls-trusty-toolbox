<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The INI files of the game: the files on the left (the mods' own under From mods), the lines of the open file on the
     right, grouped by [Section] under a search field. A line is a fixed value (set by an option, with a link to it, or
     by a mod, with a tag) or one to edit. The files are names, the lines are data: the page maps them to its actions.
     file / q are v-model; edit gives a line's id and its new text, go the id of the option a line links to. -->
<script setup lang="ts">
import UiButton from './UiButton.vue'
import UiField from './UiField.vue'
import UiSearch from './UiSearch.vue'
import UiTag from './UiTag.vue'

export interface IniLine {
  id: string
  key: string
  value: string
  /* edit: a text field; else the value shows muted */
  edit?: boolean | undefined
  /* hl: the line the user was sent to */
  hl?: boolean | undefined
  /* tag: a warning tag after the value (Edited here, Overridden by Look) */
  tag?: string | undefined
  /* link: the id of the option that sets this line; the link button gives its title */
  link?: string | undefined
  linkTitle?: string | undefined
  /* k: the focus key of the field */
  k?: string | undefined
}
export interface IniSection { name: string; lines: IniLine[] }
defineProps<{
  files: string[]
  mods: string[]
  none: string
  ph: string
  sections: IniSection[]
  /* ro: a note after the search field (Read only: the mod owns this file) */
  ro?: string | undefined
  empty: string
}>()
const emit = defineEmits<{ edit: [id: string, value: string]; go: [id: string] }>()
const file = defineModel<string>('file', { required: true })
const q = defineModel<string>('q', { default: '' })
</script>

<template>
  <div class="gsini ui-ini">
    <div class="inil" role="group" aria-label="INI files">
      <div class="gsub">INI files</div>
      <button
        v-for="n in files" :key="n" type="button" :class="{ on: n === file }" :aria-current="n === file"
        @click="file = n"
      >
        <span class="mono">{{ n }}</span>
      </button>
      <div class="gsub">From mods</div>
      <button
        v-for="n in mods" :key="n" type="button" :class="{ on: n === file }" :aria-current="n === file"
        @click="file = n"
      >
        <span class="mono">{{ n }}</span>
      </button>
      <div v-if="!mods.length" class="muted inie">{{ none }}</div>
    </div>
    <div class="inip">
      <div class="inih">
        <UiSearch v-model="q" label="Search lines" :ph="ph" />
        <span v-if="ro" class="muted">{{ ro }}</span>
      </div>
      <div v-if="!sections.length" class="muted inie">{{ empty }}</div>
      <template v-for="s in sections" :key="s.name">
        <div class="gh2 ini mono">[{{ s.name }}]</div>
        <div v-for="l in s.lines" :key="l.id" class="grow" :class="{ dim: !l.edit, hl: l.hl }">
          <label class="gl mono" :for="`ini-${l.id}`">{{ l.key }}</label>
          <span class="gc">
            <UiField
              v-if="l.edit" :id="`ini-${l.id}`" :model-value="l.value" :label="l.key" :k="l.k" mono compact
              @update:model-value="emit('edit', l.id, $event ?? '')"
            />
            <span v-else class="mono muted">{{ l.value }}</span>
            <UiTag v-if="l.tag" :label="l.tag" tone="warn" />
            <UiButton
              v-if="l.link" kind="ghost" icon="link" :title="l.linkTitle" @click="emit('go', l.link)"
            />
          </span>
        </div>
      </template>
    </div>
  </div>
</template>

<style>
.ui-ini .grow.hl {
  background: var(--sel);
  border-radius: var(--ui-r-row);
}

.ui-ini .gl {
  font-size: 0.88rem;
  font-weight: 400;
}

.ui-ini .grow.dim .gl {
  color: var(--muted);
}
</style>

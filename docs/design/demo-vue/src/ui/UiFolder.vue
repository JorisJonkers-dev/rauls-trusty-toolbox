<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- THE folder: shows, finds and edits one folder, the same everywhere (Setup, Settings, System).
     The path sits in the standard field and is typed in directly (Enter or leaving the field commits it). Inside the
     field: the state icon on the left; on the right Find (looks on the drives), the folder (opens the picker) and open
     (shows it in the file manager). space: the free room on the folder's drive and what is
     needed, drawn as one block with the bar and "142 GB free on D:" under it. -->
<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import UiBar from './UiBar.vue'
import UiButton from './UiButton.vue'
import UiField from './UiField.vue'
import UiStatus from './UiStatus.vue'

const p = defineProps<{
  id: string
  label: string
  path: string
  state: 'ok' | 'warn' | 'err' | 'run' | 'off'
  /* fixed: the Toolbox decides this folder; it shows and opens, it is not typed in or picked */
  fixed?: boolean | undefined
  none?: string | undefined
  why?: string | undefined
  find?: boolean | undefined
  space?: { free: number; need: number } | undefined
}>()
const emit = defineEmits<{ commit: [path: string]; browse: []; find: []; open: [] }>()
const draft = ref(p.path)
watch(() => p.path, (v) => {
  draft.value = v
})
function commit(): void {
  const v = draft.value.trim()
  if (v !== p.path) emit('commit', v)
}
const drive = computed(() => /^[a-z]:/i.exec(p.path)?.[0].toUpperCase() ?? (p.path.split(/[\\/]/).find(Boolean) ?? ''))
const low = computed(() => !!p.space && p.space.free < p.space.need * 1.5)
</script>

<template>
  <div class="ui-folder" :class="{ low }">
    <UiField
      :id="id" v-model="draft" :label="label" mono :ro="fixed" :error="state === 'err' ? why : undefined"
      :hint="state === 'err' ? undefined : !path && none ? none : why" @enter="commit" @blur="commit"
    >
      <template #lead><UiStatus :kind="state === 'off' ? 'wait' : state" :title="why" /></template>
      <template #trail>
        <UiButton v-if="find" kind="ghost" sm icon="search" title="Look for it on the drives" :busy="state === 'run'" @click="emit('find')" />
        <slot name="extra" />
        <UiButton v-if="!fixed" kind="ghost" sm icon="folder" title="Browse for the folder" @click="emit('browse')" />
        <UiButton kind="ghost" sm icon="ext" title="Open the folder in the file manager" :dis="!path || state === 'err'" @click="emit('open')" />
      </template>
    </UiField>
    <slot />
    <div v-if="space && path && (state === 'ok' || state === 'warn')" class="ui-folder-space">
      <UiBar :segs="[['hitch', Math.min(space.need, space.free), 'Reserved for mods']]" :total="Math.max(space.free, 1)" />
      <span class="ui-folder-info">
        <UiStatus
:kind="low ? 'warn' : 'ok'"
          :label="`${space.free} GB free on ${drive}`"
        />
        <span class="warnc">· about {{ space.need }} GB needed</span>
      </span>
    </div>
  </div>
</template>

<style>
/* the folder block: one shared background for the field, its buttons and the space under it */
.ui-folder {
  display: grid;
  gap: var(--ui-gap-l);
  padding: var(--ui-pad-card);
  border-radius: var(--ui-r-card);
  background: var(--raise);

  .ft {
    display: flex;
    gap: 2px;
  }

  /* the space block is also drawn by UiFindBar */
  .ui-folder-space {
    display: grid;
    gap: 6px;
  }

  .ui-folder-info {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    font-size: 0.88rem;
  }
}

/* in a list of rows the folder is one row, with no block of its own */
.ui-group .rows > .ui-folder {
  background: none;
  border-radius: 0;
  padding: 10px var(--ui-pad-card);
}
</style>

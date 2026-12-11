<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- One mod to download by hand: its icon, name and site; the file to pick (name, version and size) in an accent box;
     what is going on (idle: what to do, waiting: watching the folder, found, wrong file, skipped); #default holds the
     actions (Open page, I already have it). -->
<script setup lang="ts">
import { computed } from 'vue'
import UiIcon from './UiIcon.vue'

const p = defineProps<{
  name: string
  site: string
  file: string
  meta: string
  state: 'idle' | 'waiting' | 'found' | 'wrong' | 'skipped'
  folder?: string | undefined
}>()
const line = computed((): [cls: string, icon: string, title: string, text: string] => {
  switch (p.state) {
    case 'waiting': return [
      '',
      'refresh',
      `Watching ${p.folder ?? 'Downloads'}…`,
      'It moves on by itself when the file is here.',
    ]
    case 'found': return [
      'okc',
      'ok',
      `Found ${p.file}`,
      'The right version. Moving on…',
    ]
    case 'wrong': return [
      'warnc',
      'warn',
      'That is a different file',
      'Download the right file from the page, or pick the file yourself.',
    ]
    case 'skipped': return [
      'muted',
      'off',
      'Skipped',
      'You can come back to it from the summary.',
    ]
    default: return [
      'muted',
      'info',
      '',
      'Open the page, download the file, and we pick it up from your Downloads folder.',
    ]
  }
})
</script>

<template>
  <div class="card mdwcard">
    <div class="mdwth"><UiIcon name="mods" :size="28" /></div>
    <div class="mdwc">
      <div class="mdwh"><h3>{{ name }}</h3><span class="mdwsite muted"><UiIcon name="ext" :size="14" />{{ site }}</span></div>
      <div class="mdwpick"><span class="mdwpl">Pick this file</span><b class="mono">{{ file }}</b><span class="muted">{{ meta }}</span></div>
      <div class="mdws" :class="line[0]" role="status">
        <UiIcon :name="line[1]" :size="16" :cls="state === 'waiting' ? 'spin' : ''" /><b v-if="line[2]">{{ line[2] }}</b><span :class="{ muted: !!line[2] }">{{ line[3] }}</span>
      </div>
      <div class="mdwa"><slot /></div>
    </div>
  </div>
</template>

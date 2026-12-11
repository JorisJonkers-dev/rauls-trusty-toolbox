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
      'ok',
      'ok',
      `Found ${p.file}`,
      'The right version. Moving on…',
    ]
    case 'wrong': return [
      'warn',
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
  <div class="ui-mp">
    <div class="ui-mp-th"><UiIcon name="mods" :size="28" /></div>
    <div class="ui-mp-c">
      <div class="ui-mp-h"><h3>{{ name }}</h3><span class="ui-mp-site"><UiIcon name="ext" :size="14" />{{ site }}</span></div>
      <div class="ui-mp-pick">
        <span class="ui-mp-pl">Pick this file</span><b class="ui-mp-file">{{ file }}</b><span class="ui-mp-meta">{{ meta }}</span>
      </div>
      <div class="ui-mp-s" :class="line[0] && `ui-mp-s-${line[0]}`" role="status">
        <UiIcon :name="line[1]" :size="16" :cls="state === 'waiting' ? 'spin' : ''" /><b v-if="line[2]">{{ line[2] }}</b><span :class="{ 'ui-mp-dim': !!line[2] }">{{ line[3] }}</span>
      </div>
      <div class="ui-mp-a"><slot /></div>
    </div>
  </div>
</template>

<style>
/* one mod to download by hand: its picture, its name and site, the file to pick, what is going on, the actions */
.ui-mp {
  display: flex;
  gap: 16px;
  align-items: flex-start;
  margin: 0;
  padding: 16px;
  border-radius: var(--ui-r-card);
  background: var(--raise2);

  [data-hc="1"] & {
    border: 1px solid var(--line);
  }
}

.ui-mp-th {
  display: flex;
  flex: none;
  align-items: center;
  justify-content: center;
  width: 72px;
  height: 72px;
  border-radius: var(--ui-r-tile);
  background: var(--raise);
  color: var(--muted);
}

.ui-mp-c {
  display: flex;
  flex: 1;
  flex-direction: column;
  gap: var(--ui-gap-l);
  min-width: 0;
}

.ui-mp-h {
  display: flex;
  flex-wrap: wrap;
  gap: var(--ui-gap-l);
  align-items: baseline;

  h3 {
    margin: 0;
    font-size: 1.2rem;
  }
}

.ui-mp-site {
  display: inline-flex;
  gap: 6px;
  align-items: center;
  color: var(--muted);
}

.ui-mp-pick {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 10px var(--ui-gap-l);
  border: 1px solid color-mix(in srgb, var(--accent) 40%, transparent);
  border-radius: var(--ui-r-card);
  background: color-mix(in srgb, var(--accent) 12%, transparent);
}

.ui-mp-pl {
  color: var(--accent);
  font-size: 0.78rem;
  font-weight: 700;
  letter-spacing: 0.04em;
  text-transform: uppercase;
}

.ui-mp-file {
  overflow-wrap: anywhere;
  cursor: text;
  font-family: var(--mono);
  font-size: 1rem;
  user-select: text;
}

.ui-mp-meta,
.ui-mp-dim,
.ui-mp-s-muted {
  color: var(--muted);
}

.ui-mp-s {
  display: flex;
  gap: 10px;
  align-items: center;
  min-height: 32px;

  &.ui-mp-s-ok {
    color: var(--ok);
  }

  &.ui-mp-s-warn {
    color: var(--warn);
  }
}

.ui-mp-a {
  display: flex;
  flex-wrap: wrap;
  gap: var(--ui-gap-m);
  align-items: center;
}
</style>

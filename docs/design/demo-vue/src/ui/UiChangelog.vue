<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The release notes under an open row (#detail of UiRow): an optional muted title, then each release with its version, its date,
     an optional status (Installed, With the update) and its lines, each a Feature or a Fix. -->
<script setup lang="ts">
import UiStatus from './UiStatus.vue'
import UiTag from './UiTag.vue'

export interface Release {
  version: string
  date: string
  tag?: { label: string; kind: 'ok' | 'info' | 'warn' } | undefined
  lines: [kind: 'feat' | 'fix', text: string][]
}
defineProps<{ releases: Release[]; title?: string | undefined }>()
</script>

<template>
  <div class="mdet ui-changes">
    <div v-if="title" class="muted ui-changes-t">{{ title }}</div>
    <template v-for="r in releases" :key="r.version">
      <div class="ui-changes-h">
        <b class="mono">{{ r.version }}</b><span class="muted">{{ r.date }}</span>
        <UiStatus v-if="r.tag" :kind="r.tag.kind" :label="r.tag.label" />
      </div>
      <div v-for="(l, i) in r.lines" :key="i" class="ui-changes-l">
        <UiTag :label="l[0] === 'feat' ? 'Feature' : 'Fix'" :tone="l[0] === 'feat' ? 'acc' : ''" /><span>{{ l[1] }}</span>
      </div>
    </template>
  </div>
</template>

<style>
.ui-changes {
  display: block;
  padding-left: 48px;

  .ui-changes-t {
    margin: 4px 0;
  }

  .ui-changes-h {
    display: flex;
    gap: 10px;
    align-items: center;
    margin: 8px 0 4px;
  }

  .ui-changes-l {
    display: flex;
    gap: 8px;
    align-items: center;
    padding: 3px 0;
  }
}
</style>

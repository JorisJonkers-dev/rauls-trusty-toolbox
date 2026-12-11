<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Setup, Engine: the engine installs by itself when the step opens. One row with its state, and the progress bar
     under it, which stays (full) when the install is done. Next is never greyed out: pressed before the engine is in,
     it turns red and shakes and the row says Required. A failed download offers Try again on the row. -->
<script setup lang="ts">
import type { RowParts } from '../ui'
import { computed, ref, watch } from 'vue'
import { act, G, tick } from '../bridge'
import { UiButton, UiNotice, UiPanel, UiRow, UiRows, UiStatus, UiTimeBar, UiWizNav } from '../ui'

const PARTS: RowParts = {
  lead: '24px',
  meta: ['160px'],
  acts: 'max-content',
}
const STEPS = ['Downloading', 'Checking the download', 'Unpacking']
const tried = ref(false)
/* where the bar stood last, so a failed download keeps its place */
const last = ref(0)
const shake = ref(false)
const v = computed(() => {
  tick()
  const j = G.J.wengine
  const p = typeof j === 'object' && j !== null && 'p' in j && typeof j.p === 'number'
    ? j.p
    : null
  const done = !!G.S.wiz.engine
  const err = !!G.U.wEngErr && p === null
  return {
    p,
    done,
    err,
    step: Math.min(2, Math.floor((p ?? last.value) * 3)),
  }
})
watch(() => v.value.p, (p) => {
  if (p !== null) last.value = p
})
/* starts by itself whenever the engine is neither in, nor installing, nor failed */
watch(() => !v.value.done && v.value.p === null && !v.value.err, (idle) => {
  if (idle) act('wizEngine')
}, { immediate: true })
const pct = computed(() => v.value.done
  ? 100
  : Math.round((v.value.p ?? last.value) * 100))
const blocked = computed(() => tried.value && !v.value.done)
function next(): void {
  if (v.value.done) {
    act('wizNext')
    return
  }
  tried.value = true
  shake.value = false
  requestAnimationFrame(() => (shake.value = true))
}
function install(): void {
  tried.value = false
  act('wizEngine')
}
</script>

<template>
  <UiPanel>
  <UiRows>
    <UiRow :parts="PARTS" name="Engine 0.24.0" sub="Runs the game, script extenders built in · 182 MB">
      <template #lead><UiStatus :kind="v.done ? 'ok' : v.err || blocked ? 'fail' : v.p !== null ? 'run' : 'wait'" /></template>
      <template #meta0>
        <UiStatus v-if="v.done" kind="ok" label="Installed" />
        <UiStatus v-else-if="v.err" kind="fail" label="Download failed" />
        <UiStatus v-else-if="blocked" kind="fail" label="Required" />
        <UiStatus v-else-if="v.p !== null" kind="run" label="Installing" />
        <UiStatus v-else kind="wait" label="Not installed" />
      </template>
      <template #acts>
        <UiButton v-if="v.err" kind="sec" verb="download" label="Try again" :class="{ 'ui-nudge': blocked }" @click="install" />
      </template>
    </UiRow>
  </UiRows>
  <UiTimeBar
    :label="v.done ? 'Engine installed' : v.err ? 'The download stopped' : 'Installing the engine'"
    :segs="[[v.err ? 'err' : 'ok', pct]]" :total="100" :centre="`${pct} %`"
    :left="v.done ? undefined : `Step ${v.step + 1} of 3 · ${STEPS[v.step]}`"
  />
  <UiNotice v-if="v.err" kind="err" inline text="The download stopped. Check your connection, then try again." />
  </UiPanel>
  <UiWizNav>
    <template #back><UiButton kind="ghost" icon="back" label="Back" @click="act('wizBack')" /></template>
    <UiButton
      kind="primary" label="Next" :danger="blocked" :class="{ 'ui-shake': shake && blocked }"
      @click="next" @animationend="shake = false"
    />
  </UiWizNav>
</template>

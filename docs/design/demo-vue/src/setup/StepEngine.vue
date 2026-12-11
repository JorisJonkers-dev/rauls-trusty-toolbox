<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Setup, Engine: one row with the engine, its state and the Install engine button on the row itself. Next is never
     greyed out: pressed before the engine is in, it turns red and shakes, the row says why, and Install engine pulses. -->
<script setup lang="ts">
import type { RowParts } from '../ui'
import { computed, ref } from 'vue'
import { act, G, tick } from '../bridge'
import { UiButton, UiNotice, UiQuestion, UiRow, UiRows, UiStatus, UiTimeBar, UiWizNav } from '../ui'

const PARTS: RowParts = {
  lead: '24px',
  meta: ['160px'],
  acts: 'max-content',
}
const STEPS = ['Downloading', 'Checking the download', 'Unpacking']
const tried = ref(false)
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
    step: p === null
      ? 0
      : Math.min(2, Math.floor(p * 3)),
  }
})
const blocked = computed(() => tried.value && !v.value.done && v.value.p === null)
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
  <UiQuestion icon="bolt" q="Install the engine" sub="Runs the game, script extenders built in." />
  <UiRows>
    <UiRow :parts="PARTS" name="Engine 0.24.0" sub="Runs the game · script extenders built in · 182 MB">
      <template #lead><UiStatus :kind="v.done ? 'ok' : v.err || blocked ? 'fail' : v.p !== null ? 'run' : 'wait'" /></template>
      <template #meta0>
        <UiStatus v-if="v.p !== null" kind="run" :label="`${Math.round(v.p * 100)} %`" />
        <UiStatus v-else-if="v.done" kind="ok" label="Installed" />
        <UiStatus v-else-if="v.err" kind="fail" label="Download failed" />
        <UiStatus v-else-if="blocked" kind="fail" label="Needed to go on" />
        <UiStatus v-else kind="wait" label="Not installed" />
      </template>
      <template #acts>
        <UiButton
          v-if="!v.done && v.p === null" kind="sec" verb="download" :label="v.err ? 'Try again' : 'Install engine'"
          :class="{ 'ui-nudge': blocked }" @click="install"
        />
      </template>
    </UiRow>
  </UiRows>
  <UiTimeBar
    v-if="v.p !== null" label="Installing the engine" :pct="Math.round(v.p * 100)" :total="1"
    :left="`Step ${v.step + 1} of 3 · ${STEPS[v.step]}`"
  />
  <UiNotice v-if="v.err" kind="err" inline text="The download stopped. Check your connection, then try again." />
  <UiWizNav>
    <template #back><UiButton kind="ghost" icon="back" label="Back" @click="act('wizBack')" /></template>
    <UiButton
      kind="primary" label="Next" :danger="blocked" :busy="v.p !== null" :class="{ 'ui-shake': shake && blocked }"
      @click="next" @animationend="shake = false"
    />
  </UiWizNav>
</template>

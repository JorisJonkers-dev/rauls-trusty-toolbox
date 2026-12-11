<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The stepper: a check for a finished step, the number otherwise, the name under each, the current one in bold. Used for
     Setup's steps and for the stages inside one step. A finished step is a button back to it (emits go with its index);
     steps after the current one are not, unless reach says they may be opened. Optional per step: a short count after
     the name (notes), a turning icon while it still works (busy), a dash when it was passed without work (skipped). -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

const p = withDefaults(defineProps<{
  steps: string[]
  cur: number
  label?: string | undefined
  notes?: (string | undefined)[] | undefined
  busy?: number[] | undefined
  skipped?: number[] | undefined
  /* reach: the last step that may be opened; without it only the steps before the current one */
  reach?: number | undefined
}>(), {
  notes: () => [],
  busy: () => [],
  skipped: () => [],
})
const emit = defineEmits<{ go: [i: number] }>()
const can = (i: number): boolean => i !== p.cur && i <= Math.max(p.cur - 1, p.reach ?? -1)
function look(i: number): 'cur' | 'busy' | 'skipped' | 'done' | 'todo' {
  if (i === p.cur) return 'cur'
  if (p.busy.includes(i)) return 'busy'
  if (p.skipped.includes(i)) return 'skipped'
  return i < p.cur
    ? 'done'
    : 'todo'
}
</script>

<template>
  <div class="stp wstp" :aria-label="label ?? 'Setup steps'">
    <div
      v-for="(t, i) in steps" :key="i" class="s" :class="[look(i), { on: i < cur }]"
      :aria-current="i === cur ? 'step' : undefined"
    >
      <component
        :is="can(i) ? 'button' : 'span'" class="ui-stp-go" :type="can(i) ? 'button' : undefined"
        :title="can(i) ? `Go to ${t}` : t" @click="can(i) && emit('go', i)"
      >
        <span class="n">
          <UiIcon v-if="look(i) === 'done'" name="check" :size="14" />
          <UiIcon v-else-if="look(i) === 'busy'" name="refresh" :size="14" cls="spin" />
          <UiIcon v-else-if="look(i) === 'skipped'" name="off" :size="14" />
          <template v-else>{{ i + 1 }}</template>
        </span>
        <span class="lb">{{ t }}<span v-if="notes[i]" class="ui-stp-note"> · {{ notes[i] }}</span></span>
      </component>
    </div>
  </div>
</template>

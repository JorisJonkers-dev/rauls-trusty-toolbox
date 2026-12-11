<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The stepper: a check for a finished step, the number otherwise, the name under each, the current one in bold. Used for
     Setup's steps and for the stages inside one step. A finished step is a button back to it (emits go with its index);
     steps after the current one are not, unless reach says they may be opened. A step passed without work shows a dash
     (skipped). The stepper shows where you are, not how far the work is: no counts in it. -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

const p = withDefaults(defineProps<{
  steps: string[]
  cur: number
  label?: string | undefined
  skipped?: number[] | undefined
  /* reach: the last step that may be opened; without it only the steps before the current one */
  reach?: number | undefined
  /* notes: a muted line under each step name; bad: the steps drawn red (a step that cannot go on) */
  notes?: string[] | undefined
  bad?: number[] | undefined
}>(), {
  skipped: () => [],
})
const emit = defineEmits<{ go: [i: number] }>()
const can = (i: number): boolean => i !== p.cur && i <= Math.max(p.cur - 1, p.reach ?? -1)
function look(i: number): 'cur' | 'skipped' | 'done' | 'todo' {
  if (i === p.cur) return 'cur'
  if (p.skipped.includes(i)) return 'skipped'
  return i < p.cur
    ? 'done'
    : 'todo'
}
</script>

<template>
  <div class="stp wstp" :aria-label="label ?? 'Setup steps'">
    <div
      v-for="(t, i) in steps" :key="i" class="s" :class="[look(i), { on: i < cur, bad: bad?.includes(i) }]"
      :aria-current="i === cur ? 'step' : undefined"
    >
      <component
        :is="can(i) ? 'button' : 'span'" class="ui-stp-go" :type="can(i) ? 'button' : undefined"
        :title="can(i) ? `Go to ${t}` : t" @click="can(i) && emit('go', i)"
      >
        <span class="n">
          <UiIcon v-if="look(i) === 'done'" name="check" :size="14" />
          <UiIcon v-else-if="look(i) === 'skipped'" name="off" :size="14" />
          <template v-else>{{ i + 1 }}</template>
        </span>
        <span class="lb">{{ t }}<span v-if="notes?.[i]" class="ui-stp-note">{{ notes[i] }}</span></span>
      </component>
    </div>
  </div>
</template>

<style>
/* a step of the stepper: one column of circle and name; a step that can be opened is a button */
.wstp {
  .ui-stp-go {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    max-width: 100%;
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    position: relative;
    z-index: 1;
  }

  button.ui-stp-go {
    cursor: pointer;

    &:hover {
      .n {
        filter: brightness(1.12);
        box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 25%, transparent);
      }

      .lb {
        color: var(--text);
      }
    }

    &:focus-visible {
      outline: none;

      .n {
        outline: 2px solid var(--accent);
        outline-offset: 2px;
      }
    }
  }

  .ui-stp-note {
    display: block;
    font-weight: 400;
    color: var(--muted);
  }

  .s.bad .n {
    background: var(--err);
    color: var(--on-accent);
  }

  .s.skipped .n {
    background: var(--raise2);
    color: var(--muted);
  }
}
</style>

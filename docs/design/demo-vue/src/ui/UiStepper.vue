<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's stepper (Setup): a check for a finished step, the number otherwise, the name under each, the current in bold.
     A finished step is a button: it goes back to that step (emits go with its index). Steps after the current one are not
     buttons: no going forward past what is not done yet. -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

defineProps<{ steps: string[]; cur: number; label?: string | undefined }>()
const emit = defineEmits<{ go: [i: number] }>()
</script>

<template>
  <div class="stp wstp" :aria-label="label ?? 'Setup steps'">
    <div
      v-for="(t, i) in steps" :key="t" class="s" :class="{ done: i < cur, cur: i === cur, on: i < cur }"
      :aria-current="i === cur ? 'step' : undefined"
    >
      <button v-if="i < cur" type="button" class="ui-stp-go" :title="`Back to ${t}`" :aria-label="`${t}, done: go back to it`" @click="emit('go', i)">
        <span class="n"><UiIcon name="check" :size="14" /></span>
        <span class="lb">{{ t }}</span>
      </button>
      <template v-else>
        <span class="n" :aria-label="`${t}${i === cur ? ', current' : ''}`">{{ i + 1 }}</span>
        <span class="lb">{{ t }}</span>
      </template>
    </div>
  </div>
</template>

<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's stepper (Setup): a check for a finished step, the number otherwise, the name under each, the current in bold. -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

defineProps<{ steps: string[]; cur: number; label?: string | undefined }>()
</script>

<template>
  <div class="stp wstp" :aria-label="label ?? 'Setup steps'">
    <div
      v-for="(t, i) in steps" :key="t" class="s" :class="{ done: i < cur, cur: i === cur, on: i < cur }"
      :aria-current="i === cur ? 'step' : undefined" :title="t"
      :aria-label="`${t}${i < cur ? ', done' : i === cur ? ', current' : ''}`"
    >
      <span class="n"><UiIcon v-if="i < cur" name="check" :size="14" /><template v-else>{{ i + 1 }}</template></span>
      <span class="lb">{{ t }}</span>
    </div>
  </div>
</template>

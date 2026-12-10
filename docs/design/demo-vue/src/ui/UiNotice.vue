<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's notice: icon, one short sentence, a Details link when there is more, at most one action on the line.
     The Details dialog belongs to the shared dialog system, so the notice is drawn by its one builder. -->
<script setup lang="ts">
import { computed } from 'vue'
import { G } from '../bridge'

const p = defineProps<{ kind: 'info' | 'ok' | 'warn' | 'err'; text: string; details?: string | undefined; act?: string | undefined; icon?: string | undefined; inline?: boolean | undefined }>()
const html = computed(() => G.notice(p.kind, p.text, {
  ...(p.details
    ? { details: p.details }
    : {}),
  ...(p.act
    ? { act: p.act }
    : {}),
  ...(p.icon
    ? { icon: p.icon }
    : {}),
  ...(p.inline
    ? { inline: true }
    : {}),
}))
</script>

<template>
<div class="ui-html" v-html="html" />
</template>

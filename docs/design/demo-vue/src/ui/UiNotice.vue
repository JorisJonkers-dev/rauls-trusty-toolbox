<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's notice: icon, one short sentence, a Details link when there is more, at most one action on the line
     (#action). Details opens the shared dialog with the text (#details, or details) and any more buttons (#more).
     inline: inside a dialog, the text sits under the sentence and there is no Details link. -->
<script setup lang="ts">
import { computed, ref, useSlots } from 'vue'
import { providePlace } from './context'
import UiButton from './UiButton.vue'
import UiDialog from './UiDialog.vue'
import UiIcon from './UiIcon.vue'
import UiLink from './UiLink.vue'

const p = defineProps<{
  kind: 'info' | 'ok' | 'warn' | 'err' | 'acc'
  text: string
  details?: string | undefined
  title?: string | undefined
  icon?: string | undefined
  inline?: boolean | undefined
  /* spin: the icon turns, for a notice about work that is going on (kind acc) */
  spin?: boolean | undefined
}>()

providePlace('notice')

const ICON = {
  info: 'info',
  ok: 'ok',
  warn: 'warn',
  err: 'err',
  acc: 'refresh',
}
const slots = useSlots()
const more = computed(() => !!(p.details || slots.details || slots.more))
const role = computed(() => p.kind === 'err' || p.kind === 'warn'
  ? 'alert'
  : 'status')
const open = ref(false)
</script>

<template>
  <div v-if="inline" class="notice inl" :class="kind" :role="role">
    <UiIcon :name="icon ?? ICON[kind]" :cls="spin ? 'spin' : ''" />
    <span class="nb"><span class="nt">{{ text }}</span><span v-if="details || $slots.details" class="nd"><slot name="details">{{ details }}</slot></span></span>
    <span v-if="$slots.action" class="na"><slot name="action" /></span>
  </div>
  <div v-else class="notice" :class="kind" :role="role">
    <UiIcon :name="icon ?? ICON[kind]" :cls="spin ? 'spin' : ''" />
    <span class="nt" :title="text">{{ text }}</span>
    <UiLink v-if="more" label="Details" in-notice @click="open = true" />
    <span v-if="$slots.action" class="na"><slot name="action" /></span>
    <Teleport v-if="open" to="body">
      <UiDialog :title="title ?? text.split(':')[0] ?? text" @close="open = false">
        <div class="ndet"><slot name="details">{{ details }}</slot></div>
        <template #actions>
          <slot name="more" />
          <UiButton :kind="$slots.more ? 'ghost' : 'primary'" label="Close" @click="open = false" />
        </template>
      </UiDialog>
    </Teleport>
  </div>
</template>

<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The one group (approved A, the Installed group): a square header with the name, the count chip in its fixed slot, the
     switch or lock, the ⋮ menu and the fold; its rows under it, square with dividers. Every grouped list and every
     settings section is a UiGroup. act/arg fold it; open: whether it shows its rows. -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

withDefaults(defineProps<{
  title: string
  act?: string | undefined
  arg: string
  open?: boolean | undefined
  foldable?: boolean | undefined
  grip?: boolean | undefined
}>(), {
  act: 'secS',
  open: true,
  foldable: true,
  grip: false,
})
</script>

<template>
  <section class="sec grp ui-group">
    <div class="sech" :class="{ click: foldable }" :data-act="foldable ? act : undefined" :data-arg="foldable ? arg : undefined">
      <span class="grip" :style="grip ? undefined : 'visibility:hidden'" :data-grip="grip ? 'group' : undefined" :data-id="arg">
        <UiIcon name="grip" :size="16" />
      </span>
      <button
        v-if="foldable" type="button" class="t" :data-act="act" :data-arg="arg" :data-k="`grp:${arg}`"
        :aria-expanded="open"
      >
        {{ title }}
      </button>
      <span v-else class="t">{{ title }}</span>
      <span class="r8"><slot name="extra" /><slot name="chip" /><slot name="ctl" /><slot name="menu" /></span>
      <button
        v-if="foldable" type="button" class="fold" :class="{ on: open }" :aria-expanded="open"
        :aria-label="(open ? 'Fold ' : 'Unfold ') + title" :data-act="act" :data-arg="arg" :data-k="`${act}:${arg}`"
      >
        <UiIcon name="chev" :size="16" />
      </button>
    </div>
    <div v-if="open" class="rows"><slot /></div>
  </section>
</template>

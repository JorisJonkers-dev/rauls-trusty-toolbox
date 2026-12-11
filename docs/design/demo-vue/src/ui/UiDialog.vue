<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's dialog: the scrim, then the box with its title, its body (#default) and its buttons (#actions), right-aligned.
     size: '' (small: confirm, name, key), 'wide' (a list), 'xl' (the catalog). A click on the scrim closes it (legacy scrim action). -->
<script setup lang="ts">
withDefaults(defineProps<{ title: string; size?: '' | 'wide' | 'xl' | undefined }>(), { size: '' })
</script>

<template>
  <div class="scrim" data-act="scrim" data-arg="">
    <div
      class="dlg" :class="{ wide: size === 'wide' || size === 'xl', xl: size === 'xl' }" role="dialog" aria-modal="true"
      aria-labelledby="dlgT" data-act="noop" data-arg=""
    >
      <h2 id="dlgT">{{ title }}</h2>
      <slot />
      <div v-if="$slots.actions" class="cca"><slot name="actions" /></div>
    </div>
  </div>
</template>

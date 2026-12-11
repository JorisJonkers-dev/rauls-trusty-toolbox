<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The Back and Next of the stages inside one card, apart from the Setup buttons under the card: a line above, the way
     back on the left (#back), a short note of where things stand in the middle (#note), the way on or the stage's action
     on the right (#default). Each button names where it goes. -->
<script setup lang="ts">
defineProps<{ label: string }>()
</script>

<template>
  <nav class="ui-stagenav" :aria-label="label">
    <slot name="back" />
    <span class="ui-stagenav-note muted"><slot name="note" /></span>
    <slot />
  </nav>
</template>

<style>
/* the Back and Next of the stages inside a card */
.ui-stagenav {
  display: flex;
  align-items: center;
  gap: var(--ui-gap-m);
  min-height: 32px;
  padding-top: var(--ui-gap-l);
  border-top: 1px solid var(--line);

  .ui-stagenav-note {
    flex: 1;
    min-width: 0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    font-size: 0.88rem;

    &:first-child {
      padding-left: 2px;
    }
  }
}
</style>

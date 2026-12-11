<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Setup's welcome card: the mark (#mark) over the title, the lead and a muted line, then its one big button (#action), all centred. -->
<script setup lang="ts">
defineProps<{ title: string; lead: string; note?: string | undefined }>()
</script>

<template>
  <div class="hero welcome ui-hero">
    <slot name="mark" />
    <div><h1>{{ title }}</h1><p class="lead">{{ lead }}</p><p v-if="note" class="muted hero-note">{{ note }}</p></div>
    <div v-if="$slots.action" class="hero-act"><slot name="action" /></div>
  </div>
</template>

<style>
/* the Setup welcome card, the same wherever it is drawn */
.ui-hero {
  display: flex;
  flex-direction: column;
  gap: 28px;
  align-items: center;
  justify-content: center;
  flex-wrap: nowrap;
  text-align: center;
  background: var(--raise);
  border-radius: var(--ui-r-hero);
  padding: 28px 28px 44px;

  .lead {
    margin-left: auto;
    margin-right: auto;
  }

  .hero-note {
    margin: 0;
  }

  .hero-act {
    margin-top: 6px;
  }
}
</style>

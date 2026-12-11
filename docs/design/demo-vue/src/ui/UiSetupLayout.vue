<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The layout of a Setup screen: the stepper (#stepper) under the top bar, then the step (default slot) and its Back and
     Next (#nav, for a step whose own buttons are not part of its body) in one card under the stepper. The welcome screen
     has no stepper and no card. The legacy classes wiz, inner and wizpg stay: the legacy sheet sizes the screen with them. -->
<script setup lang="ts">
defineProps<{ welcome?: boolean | undefined; pageKey?: string | undefined }>()
</script>

<template>
  <div class="wiz ui-setup">
    <div class="inner">
      <slot name="stepper" />
      <div :class="welcome ? undefined : 'wizcard ui-setup-card'">
        <div class="pg wizpg ui-setup-pg" :data-key="pageKey"><slot /></div>
        <slot name="nav" />
      </div>
    </div>
  </div>
</template>

<style>
.ui-setup {
  /* no room kept for a bottom bar, so the step has no scroll without overflow */
  padding-bottom: var(--ui-pad-card);

  /* every Setup page starts at the same line: the welcome card where the stepper of the other steps is */
  .ui-setup-pg {
    padding-top: 0;
    padding-bottom: 0;
  }

  /* a step and its Back and Next start right under the stepper: no gap that moves with the step's height, no frame */
  .ui-setup-card {
    padding: 8px 0 0;

    .ui-setup-pg {
      margin: 0;
      padding: 0;

      /* rows sit apart by space, not lines */
      .mrow,
      .r {
        border-bottom: 0;
      }
    }

    .wiznav {
      margin-top: 28px;
    }
  }

  /* the run card of a step: its list takes the height the card has left; the folder above it costs 74px */
  .ui-panel .ui-run-list {
    max-height: 268px;
  }

  .ui-panel .ui-run:has(.ui-folder) .ui-run-list {
    max-height: 192px;
  }
}

/* the rows of a step sit apart by a gap; a list that sets its own gap (the zero specificity here) keeps it */
:where(.ui-setup .ui-setup-card .ui-setup-pg) .rows {
  display: grid;
  gap: var(--ui-gap-m);
}
</style>

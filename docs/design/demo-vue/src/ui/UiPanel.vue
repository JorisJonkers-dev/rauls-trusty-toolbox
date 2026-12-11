<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The raised card a Setup step's body sits in: rounded 10px, the raise background, 14px in. The folder block is one
     of these on its own. -->
<template>
  <div class="ui-panel"><slot /></div>
</template>

<style>
/* The raised card a Setup step's body sits in. Its parts sit one gap apart. */
.ui-panel {
  display: grid;
  gap: var(--ui-gap-l);
  padding: var(--ui-pad-card);
  border-radius: var(--ui-r-card);
  background: var(--raise);

  /* a notice brings no margin of its own */
  > .notice {
    margin: 0;
  }

  /* a row in a panel is a box like the folder field: the same height, background, line and corners */
  .rows {
    background: none;
    display: grid;
    gap: var(--ui-gap-m);

    .r {
      min-height: var(--ui-row-h);
      box-sizing: border-box;
      padding: 6px var(--ui-pad-card);
      background: var(--raise2);
    }
  }

  /* a folder in a card has no block of its own */
  > .ui-folder {
    background: none;
    padding: 0;
    border-radius: 0;
  }

  /* sections of a card: a line and room between one folder block, row list or pick list and the next */
  > .ui-folder + .ui-folder,
  > .ui-folder + .rows,
  > .ui-pcards + .ui-pcards {
    margin-top: var(--ui-gap-s);
    padding-top: var(--ui-pad-card);
    border-top: 1px solid var(--line);
  }

  /* the stepper of a step's own stages, at the top of its card: Setup's stepper, one size smaller */
  > .stp.wstp {
    background: none;
    border-radius: 0;
    margin: 0;
    padding: 0 0 var(--ui-gap-l);
    border-bottom: 1px solid var(--line);

    .n {
      width: 24px;
      height: 24px;
      font-size: 0.8rem;
    }

    .s::after {
      top: 10px;
    }

    .ui-stp-go {
      gap: 6px;
    }
  }
}

/* the legacy list rules square and unframe every row with !important; a row in a card keeps its box */
/* stylelint-disable declaration-no-important -- the force layer exists to beat the legacy sheet's !important */
@layer force {
  .ui-panel .rows .r {
    border-radius: var(--ui-r-row) !important;
    border: 1px solid var(--line) !important;
  }
}
/* stylelint-enable declaration-no-important */
</style>

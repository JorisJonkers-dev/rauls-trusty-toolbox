<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- One section of settings: its heading, then its rows (UiSetRow). Use this on a settings page (a row-high heading that
     can fold, an anchor, sections 28px apart); a titled part of any other page or dialog is UiSection. UiSetGap splits it into groups without a second
     heading. id: the anchor the search and the sidebar jump to. foldable: the heading is a button with a chevron that
     opens and closes the rows (v-model:open, closed by default). -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

defineProps<{ title: string; id?: string | undefined; foldable?: boolean | undefined }>()
const open = defineModel<boolean | undefined>('open', { default: false })
</script>

<template>
  <section :id="id" class="ui-setsec">
    <h3 v-if="!foldable" class="ui-setsh">{{ title }}</h3>
    <h3 v-else class="ui-setsh ui-gsfold">
      <button type="button" :aria-expanded="open" @click="open = !open">
        {{ title }}<UiIcon name="chev" :size="16" :class="{ 'ui-on': open }" />
      </button>
    </h3>
    <slot v-if="!foldable || open" />
  </section>
</template>

<style>
.ui-setsec {
  scroll-margin-top: 4px;

  & + & {
    margin-top: 28px;
  }
}

/* the heading of a section of settings */
.ui-setsh {
  display: flex;
  align-items: center;
  height: var(--h);
  margin: 0;
  padding: 0 6px;
  border: 0;
  background: none;
  color: var(--muted);
  font-size: 13px;
  font-weight: 600;

  /* a foldable heading: the whole line is the button, the chevron at the end turns when it is open */
  &.ui-gsfold {
    padding: 0;

    > button {
      all: unset;
      box-sizing: border-box;
      display: flex;
      align-items: center;
      justify-content: space-between;
      width: 100%;
      height: 100%;
      padding: 0 6px;
      cursor: pointer;

      &:focus-visible {
        outline: 2px solid var(--accent);
      }

      > .ui-on {
        transform: rotate(90deg);
      }
    }
  }
}
</style>

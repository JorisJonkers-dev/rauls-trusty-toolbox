<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's banner: icon, title, one line under it, actions on the right. kind: info | ok | warn | err. -->
<script setup lang="ts">
import { useArea } from './context'
import UiIcon from './UiIcon.vue'

defineProps<{ kind: 'info' | 'ok' | 'warn' | 'err'; icon: string; title: string; text?: string | undefined }>()
/* on an app page the banner is a flat line with a divider */
const flat = useArea() === 'page'
</script>

<template>
  <div class="ui-banner" :class="[`ui-b-${kind}`, { 'ui-banner-flat': flat }]" :role="kind === 'err' || kind === 'warn' ? 'alert' : 'status'">
    <span class="ui-bi"><UiIcon :name="icon" :size="22" /></span>
    <div><div class="ui-bt">{{ title }}</div><div v-if="text" class="ui-bs">{{ text }}</div></div>
    <div v-if="$slots.default" class="ui-ba"><slot /></div>
  </div>
</template>

<style>
/* the banner: a round icon, a title with a line under it, the actions at the end. On an app page it is a flat line with a divider. */
.ui-banner {
  display: flex;
  align-items: center;
  gap: var(--ui-pad-card);
  margin-bottom: var(--ui-gap-l);
  padding: var(--ui-pad-card) 16px;
  border-radius: var(--ui-r-banner);
  background: var(--raise);

  &.ui-banner-flat {
    margin: 0;
    padding: 10px var(--ui-gap-m);
    border: 0;
    border-bottom: 1px solid var(--line);
    border-radius: 0;
    background: none;
    box-shadow: none;
  }
}

:root[data-hc="1"] .ui-banner {
  border: 1px solid var(--line);
}

.ui-bi {
  display: inline-flex;
  flex: none;
  align-items: center;
  justify-content: center;
  width: 44px;
  height: 44px;
  border-radius: 50%;
  background: var(--raise2);

  .ui-b-ok > & {
    color: var(--ok);
  }

  .ui-b-warn > & {
    color: var(--warn);
  }

  .ui-b-err > & {
    color: var(--err);
  }

  .ui-b-info > & {
    color: var(--muted);
  }

  .ui-banner-flat & {
    width: auto;
    height: auto;
    border-radius: 0;
    background: none;
    color: var(--muted);
  }

  .ui-banner-flat.ui-b-ok > & {
    color: var(--ok);
  }

  .ui-banner-flat.ui-b-warn > & {
    color: var(--warn);
  }

  .ui-banner-flat.ui-b-err > & {
    color: var(--err);
  }
}

.ui-bt {
  font-weight: 650;
}

.ui-bs {
  color: var(--muted);
  font-size: 0.92rem;
}

.ui-ba {
  display: flex;
  flex: none;
  gap: var(--ui-gap-m);
  margin-left: auto;
}
</style>

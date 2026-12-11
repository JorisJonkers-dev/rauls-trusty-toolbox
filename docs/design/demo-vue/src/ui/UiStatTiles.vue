<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's stat tiles: [label, value, tone, icon] where tone is okc | warnc | errc | '' and the icon (optional) sits
     before the label in the tone's colour. -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

defineProps<{ tiles: [string, string | number, string?, string?][] }>()
</script>

<template>
  <div class="stiles">
    <div v-for="[label, value, tone, icon] in tiles" :key="label" class="stile">
      <div class="sl"><span v-if="icon" class="ui-stic" :class="tone"><UiIcon :name="icon" :size="14" /></span>{{ label }}</div>
      <div class="sv" :class="icon ? '' : tone">{{ value }}</div>
    </div>
  </div>
</template>

<style>
.stile .sl > .ui-stic {
  display: inline-flex;
  margin-right: 6px;
  vertical-align: middle;
}
</style>

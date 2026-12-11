<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- An account's picture: a circle with the first letter of its name, or an icon when there is no account yet. -->
<script setup lang="ts">
import UiIcon from './UiIcon.vue'

defineProps<{ name?: string | undefined; icon?: string | undefined }>()
</script>

<template>
  <span class="ui-avatar" :class="{ none: !name }" aria-hidden="true">
    <template v-if="name">{{ name.slice(0, 1).toUpperCase() }}</template>
    <UiIcon v-else :name="icon ?? 'user'" :size="18" />
  </span>
</template>

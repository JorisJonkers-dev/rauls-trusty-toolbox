<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A list of label and value pairs (kv): the label muted on the left, the value on the right. #value-<label> replaces one value. -->
<script setup lang="ts">
defineProps<{ items: [label: string, value: string][] }>()
</script>

<template>
  <dl class="kv">
    <template v-for="[l, v] in items" :key="l"><dt>{{ l }}</dt><dd><slot :name="`value-${l}`">{{ v }}</slot></dd></template>
  </dl>
</template>

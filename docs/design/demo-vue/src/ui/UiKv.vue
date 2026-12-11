<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A list of label and value pairs (kv): the label muted on the left, the value on the right. #value-<label> replaces one value;
     mono: the labels whose value is in the code font. -->
<script setup lang="ts">
defineProps<{ items: [label: string, value: string][]; mono?: string[] | undefined }>()
</script>

<template>
  <dl class="kv">
    <template v-for="[l, v] in items" :key="l"><dt>{{ l }}</dt><dd :class="{ mono: mono?.includes(l) }"><slot :name="`value-${l}`">{{ v }}</slot></dd></template>
  </dl>
</template>

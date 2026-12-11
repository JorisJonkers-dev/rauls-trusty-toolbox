<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A list of label and value pairs (kv): the label muted on the left, the value on the right. #value-<label> replaces one value;
     mono: the labels whose value is in the code font. -->
<script setup lang="ts">
defineProps<{ items: [label: string, value: string][]; mono?: string[] | undefined }>()
<!-- A list of label and value pairs (kv): the label muted on the left, the value on the right. A value may be a list of
     lines (one under the other); the third item of a pair says the value is a file name (code font). #value-<label>
     replaces one value. -->
<script setup lang="ts">
export type KvItem = [label: string, value: string | string[], mono?: boolean]
defineProps<{ items: KvItem[] }>()
</script>

<template>
  <dl class="kv">
    <template v-for="[l, v] in items" :key="l"><dt>{{ l }}</dt><dd :class="{ mono: mono?.includes(l) }"><slot :name="`value-${l}`">{{ v }}</slot></dd></template>
    <template v-for="[l, v, mono] in items" :key="l">
      <dt>{{ l }}</dt>
      <dd :class="{ mono }">
        <slot :name="`value-${l}`">
          <template v-if="Array.isArray(v)">
            <template v-for="(x, i) in v" :key="i"><br v-if="i">{{ x }}</template>
          </template>
          <template v-else>{{ v }}</template>
        </slot>
      </dd>
    </template>
  </dl>
</template>

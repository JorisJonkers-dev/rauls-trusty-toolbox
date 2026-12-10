<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's path: right-aligned and cut at the start, so the folder name stays visible; the full path on hover. -->
<script setup lang="ts">
defineProps<{ path: string }>()
</script>

<template>
<span class="pth" :title="path"><bdi>{{ path }}</bdi></span>
</template>

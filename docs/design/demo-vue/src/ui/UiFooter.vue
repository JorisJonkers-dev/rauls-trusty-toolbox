<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's footer: no status, only the design notes and the shortcuts on the right (#default). -->
<script setup lang="ts">
import { provideButtonScope } from './context'

provideButtonScope('foot')
</script>

<template>
  <footer class="foot"><span class="sp" /><slot /></footer>
</template>

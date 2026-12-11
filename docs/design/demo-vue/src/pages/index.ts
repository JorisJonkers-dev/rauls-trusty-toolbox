// SPDX-License-Identifier: GPL-3.0-only
/* the pages ported to Vue; every other page still renders through the legacy HTML */
import type { Component } from 'vue'
import SettingsPage from './SettingsPage.vue'
import SystemPage from './SystemPage.vue'

export const PAGES_VUE: Record<string, Component> = { settings: SettingsPage, system: SystemPage }

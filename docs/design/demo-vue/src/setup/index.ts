// SPDX-License-Identifier: GPL-3.0-only
/* The Setup steps that are Vue already, by step number. A step here renders its own Back and Next (UiWizNav). */
import type { Component } from 'vue'
import StepStorage from './StepStorage.vue'

export const STEPS_VUE: Record<number, Component> = { 2: StepStorage }

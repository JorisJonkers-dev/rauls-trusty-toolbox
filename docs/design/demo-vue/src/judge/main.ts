// SPDX-License-Identifier: GPL-3.0-only
/* The judge page: the components that are not in the approved gallery yet, each in a few versions, drawn with the real
   Vue components. The legacy app runs hidden underneath, for its state, icons and actions. */
import { createApp } from 'vue'
import { install } from '../bridge'
import JudgeApp from './JudgeApp.vue'
import '../ui/tokens.css'
import '../ui/base.css'
import '../ui/ui.css'
import './judge.css'

install()
createApp(JudgeApp).mount('#judge')

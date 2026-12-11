// SPDX-License-Identifier: GPL-3.0-only
import { createApp, nextTick } from 'vue'
import App from './App.vue'
import { afterRender, install } from './bridge'
import './ui/tokens.css'
import './ui/base.css'
import './ui/ui.css'

install()
createApp(App).mount('#app')
nextTick(afterRender)

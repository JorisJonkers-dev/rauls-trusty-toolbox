// SPDX-License-Identifier: GPL-3.0-only
/* The Vue component gallery: every shared component in src/ui, drawn on its own. Pages may use only what is here. */
import { createApp } from 'vue'
import { install } from '../bridge'
import GalleryApp from './GalleryApp.vue'
import '../ui/tokens.css'
import '../ui/base.css'
import '../ui/ui.css'
import '../judge/judge.css'

install()
createApp(GalleryApp).mount('#gallery')

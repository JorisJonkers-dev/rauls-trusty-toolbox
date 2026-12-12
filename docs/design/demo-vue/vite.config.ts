// SPDX-License-Identifier: GPL-3.0-only
// Builds the demo into one self-contained dist/index.html. The legacy demo (../demo/src) is inlined as a classic script and style
// before the Vue bundle: it holds the state, the actions and the pages not yet ported. Vue owns #app and every ported page.
import type { Plugin } from 'vite'
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import vue from '@vitejs/plugin-vue'
import { defineConfig } from 'vite'

const LEGACY = resolve(import.meta.dirname, '../demo/src')
const ORDER = [
  'icons',
  'data',
  'core',
  'row',
  'art',
  'pages',
  'wizard',
  'overlays',
  'lists',
  'nexus',
  'import',
  'extras',
  'game',
  'actions',
  'proposal',
  'v2',
  'filterbar',
  'mine',
  'manual',
  'pagebar',
]

/* The legacy sheet sits in the layer `legacy`, so every unlayered rule of the Vue side wins over its normal declarations
   whatever the selectors. The reverse holds for `!important`: an important declaration of an earlier layer beats a later
   one, and any layered one beats an unlayered one. A Vue rule that has to beat a legacy `!important` therefore goes in
   `@layer force { ... !important }`, which is declared before `legacy`. The sheet has no @import, @charset or @font-face;
   its @keyframes work inside a layer. */
const LAYERS = '@layer base, force, legacy;'

function legacy(): Plugin {
  return {
    name: 'raul-legacy',
    /* `vite dev`: the legacy files are read per request, so a change to one reloads the page */
    configureServer(server) {
      server.watcher.add(LEGACY)
      server.watcher.on('change', (f) => {
        if (f.startsWith(LEGACY))
          server.ws.send({ type: 'full-reload' })
      })
    },
    transformIndexHtml(html) {
      const css = readFileSync(`${LEGACY}/style.css`, 'utf8')
      const body = readFileSync(`${LEGACY}/body.html`, 'utf8')
      const files = ORDER.map((f) => readFileSync(`${LEGACY}/${f}.js`, 'utf8')).join('\n')
      /* the Vue side reads and writes the legacy globals by name: let and const of a classic script are not window properties */
      const access = [
        'globalThis.__legacyGet = (n) => eval(n);',
        'globalThis.__legacySet = (n, v) => { globalThis.__legacyV = v; eval(n + " = globalThis.__legacyV"); };',
      ].join('\n')
      const js = `"use strict";\n${files}\n${access}\n`
      /* the gallery and the judge page run on the components alone: they take the legacy state and actions (the script),
         not the legacy sheet or the legacy window */
      return html
        .replace('<!--layers-->', () => `<style>\n${LAYERS}\n</style>`)
        .replace('<!--legacy-script-->', () => `<div hidden>${body}</div>\n<script>\n${js.replace(/<\/script/gi, '<\\/script')}\n</script>`)
        .replace('<!--legacy-style-->', () => `<style>\n${LAYERS}\n@layer legacy {\n${css}\n}\n</style>`)
        .replace('<!--legacy-body-->', () => `${body}\n<script>\n${js.replace(/<\/script/gi, '<\\/script')}\n</script>`)
    },
  }
}

/* puts the built JS and CSS inside index.html, so the artifact is one file */
function singleFile(): Plugin {
  return {
    name: 'raul-single-file',
    enforce: 'post',
    generateBundle(_, bundle) {
      const html = Object.values(bundle).find((a) => a.fileName.endsWith('.html'))
      if (!html || html.type !== 'asset' || typeof html.source !== 'string') return
      let src = html.source
      for (const [name, a] of Object.entries(bundle)) {
        if (a.type === 'chunk' && a.isEntry) {
          src = src.replace(new RegExp(`<script type="module" crossorigin src="[^"]*${a.fileName}"></script>`), () => `<script type="module">\n${a.code.replace(/<\/script/gi, '<\\/script')}\n</script>`)
          delete bundle[name]
        } else if (a.type === 'asset' && name.endsWith('.css')) {
          src = src.replace(new RegExp(`<link rel="stylesheet" crossorigin href="[^"]*${a.fileName}">`), () => `<style>\n${a.source}\n</style>`)
          delete bundle[name]
        }
      }
      html.source = src
    },
  }
}

/* `vite build` makes the demo (dist/index.html); `vite build --mode judge` the judge page (dist/judge/judge.html) and
   `vite build --mode gallery` the component gallery (dist/gallery/gallery.html) */
export default defineConfig(({ mode }) => ({
  base: './',
  plugins: [
    vue(),
    legacy(),
    singleFile(),
  ],
  build: {
    outDir: mode === 'production'
      ? 'dist'
      : `dist/${mode}`,
    emptyOutDir: mode === 'production',
    rollupOptions: {
      input: mode === 'production'
        ? 'index.html'
        : `${mode}.html`,
    },
    cssCodeSplit: false,
    assetsInlineLimit: 100000000,
    modulePreload: false,
    target: 'es2022',
  },
}))

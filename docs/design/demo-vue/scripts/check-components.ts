// SPDX-License-Identifier: GPL-3.0-only
/* Checks that need no browser, run by `pnpm check`:
   1. every shared component (src/ui/Ui*.vue) is exported from src/ui/index.ts and shown in the gallery, so a component
      cannot exist that nobody can look at;
   2. a component the app does not use yet is on the WAITING list (built ahead of the page that will use it); the list
      only shrinks: an entry that is used, or gone, must be taken off;
   3. the legacy sheet does not grow: new styling goes into components (the count only goes down, see BUDGET);
   4. a component's classes are its own: in src/ui every class a template sets starts with `ui-`, except the bare hooks
      the legacy JS still selects (HOOKS) and the debts on PENDING_BARE (the list only shrinks);
   5. a component's <style> selects only its own `ui-` classes: a class another component's template sets is that
      component's, to be changed through a prop or a place (context.ts), not by a selector (PENDING_CROSS only shrinks). */
import { readdirSync, readFileSync, statSync } from 'node:fs'
import { basename, join } from 'node:path'
import process from 'node:process'

const ROOT = new URL('..', import.meta.url).pathname
/* lines of docs/design/demo/src/style.css; lower it when a legacy page is ported, never raise it */
const BUDGET = 1430
/* shown in no gallery page yet: a debt, take a name off when its gallery entry exists */
const NOT_SHOWN_YET = new Set(['UiPage', 'UiPath'])
/* built ahead of the legacy page that will use them: take a name off when a page uses it */
const WAITING = new Set([
  'UiHowSteps',
  'UiLegend',
  'UiModPick',
  'UiSpark',
  'UiTabs',
  'UiWindow',
])

/* bare classes the legacy JS (../demo/src) or the bridge selects, so they stay on the element; each names the file */
const HOOKS = new Set([
  'abar', // core.js: the action bar is measured
  'btn', // actions.js, core.js: [data-act] buttons
  'cca', // actions.js: the dialog's button row, to find the default button
  'click', // v2.js: a clickable section header
  'danger', // actions.js: the default button of a dialog
  'dlg', // actions.js: the open dialog
  'foot', // core.js: the footer
  'main', // core.js: the page area
  'mrow', // actions.js, v2.js: the row a drag starts from
  'mscroll', // actions.js, core.js, v2.js, bridge.ts: the scrolling page
  'pg', // actions.js, v2.js, pagebar.js: the page
  'primary', // actions.js, pages.js: the default button of a dialog
  'rows', // actions.js: the list a dragged row drops into
  'svgtip', // mine.js: the tip of a chart
  'vbar', // core.js: the action bar of a version
  'toast', // core.js: a toast
  'toasts', // core.js: the toast stack
  'wiz', // core.js, bridge.ts: the Setup area
])
/* component: bare classes it still sets for its own style (rename each to `ui-...`, then take it off) */
const PENDING_BARE: Record<string, string[]> = {}
/* component: `ui-` classes of other components its style still selects (use a prop or a place, then take it off) */
const PENDING_CROSS: Record<string, string[]> = {
  UiDownloadRun: ['ui-bar'], // the thin bar of a run: a size prop on UiBar
  UiFolder: ['ui-fld-t'], // the field's title: a prop on UiField
  UiGroup: ['ui-bar'], // the bar in a group header: a size prop on UiBar
  UiJobCard: ['ui-stt'], // the state beside the title: a place for UiStatus
  UiPanel: [
    'ui-notice',
    'ui-folder',
    'ui-rows',
    'ui-pcards',
  ], // spacing of what a panel holds: places for each
  UiRow: ['ui-btn', 'ui-stt'], // buttons and states inside a row: places for UiButton and UiStatus (row, row-open)
  UiTimeBar: ['ui-bar'], // the bar of a time bar: a size prop on UiBar
}

function walk(dir: string): string[] {
  return readdirSync(dir).flatMap((n) => {
    const p = join(dir, n)
    return statSync(p).isDirectory()
      ? walk(p)
      : [p]
  })
}
const read = (p: string): string => readFileSync(p, 'utf8')
const src = walk(join(ROOT, 'src')).filter((p) => /\.(?:vue|ts)$/.test(p))
const ui = src.filter((p) => /\/src\/ui\/[A-Z]\w+\.vue$/.test(p)).map((p) => basename(p, '.vue'))
const index = read(join(ROOT, 'src/ui/index.ts'))
const gallery = src.filter((p) => p.includes('/src/gallery/')).map(read).join('\n')
const app = src.filter((p) => !p.includes('/src/gallery/') && !p.includes('/src/ui/index.ts'))
const uses = (name: string, text: string): boolean => new RegExp(`\\b${name}\\b`).test(text)

const errors: string[] = []
for (const name of ui) {
  if (!uses(name, index)) errors.push(`${name}: not exported from src/ui/index.ts`)
  const shown = uses(name, gallery)
  if (!shown && !NOT_SHOWN_YET.has(name)) errors.push(`${name}: not shown in the gallery (src/gallery)`)
  if (shown && NOT_SHOWN_YET.has(name)) errors.push(`${name}: is in the gallery now, take it off NOT_SHOWN_YET`)
  const used = app.some((p) => !p.endsWith(`/${name}.vue`) && uses(name, read(p)))
  if (!used && !WAITING.has(name)) errors.push(`${name}: used nowhere in the app; use it, remove it, or list it as WAITING`)
  if (used && WAITING.has(name)) errors.push(`${name}: is used now, take it off WAITING`)
}
for (const name of [
  ...WAITING,
  ...NOT_SHOWN_YET,
]) {
  if (!ui.includes(name)) errors.push(`${name}: listed in this check but there is no such component`)
}
/* the part of a .vue file outside its <style> block, and the <style> block */
function parts(text: string): { code: string; css: string } {
  const i = text.indexOf('<style>')
  return i < 0
    ? { code: text, css: '' }
    : {
        code: text.slice(0, i),
        css: text.slice(i).replace(/\/\*[\s\S]*?\*\//g, ''),
      }
}
const uiFiles = src.filter((p) => /\/src\/ui\/[A-Z]\w+\.vue$/.test(p))
/* classes a template sets: static class="...", and in :class the quoted strings and the keys of an object */
function setClasses(code: string): Set<string> {
  const out = new Set<string>()
  const tpl = code.slice(code.indexOf('<template>'))
  for (const m of tpl.matchAll(/(?<![:\w@-])class="([^"]*)"/g)) {
    for (const c of (m[1] ?? '').split(/\s+/)) {
      if (c && !c.includes('{')) out.add(c)
    }
  }
  for (const m of tpl.matchAll(/:class="([^"]*)"/g)) {
    /* a string compared with, or looked up in a list, is a value, not a class */
    const v = (m[1] ?? '').replace(/\[[^\]]*\]\.includes/g, '')
    for (const q of v.matchAll(/(?<![=!]==? )'([\w -]+)'/g)) {
      for (const c of (q[1] ?? '').split(/\s+/)) {
        if (c) out.add(c)
      }
    }
    for (const o of v.matchAll(/(?<!\$)\{([^{}]*)\}/g)) {
      for (const e of (o[1] ?? '').split(',')) {
        const k = /^\s*([a-z][\w-]*)\s*(?::|$)/.exec(e)
        if (k?.[1]) out.add(k[1])
      }
    }
  }
  return out
}
/* the prefixes of classes built with ${...}: `ui-row-in-${where}` */
function dynamic(code: string): string[] {
  return [
    ...code.matchAll(/(ui-[\w-]*)\$\{/g),
  ].map((m) => m[1] ?? '')
}
const owned = new Map<string, Set<string>>()
const prefixes = new Map<string, string[]>()
for (const p of uiFiles) {
  const name = basename(p, '.vue')
  const { code } = parts(read(p))
  owned.set(name, setClasses(code))
  prefixes.set(name, dynamic(code))
}
for (const p of uiFiles) {
  const name = basename(p, '.vue')
  const { css } = parts(read(p))
  const bare = [
    ...(owned.get(name) ?? []),
  ].filter((c) => !c.startsWith('ui-') && !HOOKS.has(c))
  const pendBare = PENDING_BARE[name] ?? []
  for (const c of bare) {
    if (!pendBare.includes(c)) errors.push(`${name}: sets the bare class "${c}"; name it ui-... (or it is a legacy hook: add it to HOOKS)`)
  }
  for (const c of pendBare) {
    if (!bare.includes(c)) errors.push(`${name}: "${c}" is gone, take it off PENDING_BARE`)
  }
  const mine = (c: string): boolean => (owned.get(name)?.has(c) ?? false)
    || (prefixes.get(name) ?? []).some((q) => c.startsWith(q))
    || c === `ui-${name.slice(2).toLowerCase()}`
    || c.startsWith(`ui-${name.slice(2).toLowerCase()}-`)
  const foreign = new Set<string>()
  for (const m of css.matchAll(/\.(ui-[\w-]+)/g)) {
    const c = m[1] ?? ''
    if (mine(c)) continue
    const other = [
      ...owned.entries(),
    ].some(([n, set]) => n !== name && (set.has(c) || (prefixes.get(n) ?? []).some((q) => c.startsWith(q))))
    if (other) foreign.add(c)
  }
  const pendCross = PENDING_CROSS[name] ?? []
  for (const c of foreign) {
    if (!pendCross.includes(c)) errors.push(`${name}: its style selects .${c}, which another component sets; use a prop or a place`)
  }
  for (const c of pendCross) {
    if (!foreign.has(c)) errors.push(`${name}: .${c} is not selected any more, take it off PENDING_CROSS`)
  }
}
const lines = read(join(ROOT, '../demo/src/style.css')).split('\n').length - 1
if (lines > BUDGET) errors.push(`legacy style.css has ${lines} lines, over its budget of ${BUDGET}: style the component instead`)

if (errors.length) {
  console.error(errors.join('\n'))
  console.error(`\n${errors.length} problem(s)`)
  process.exit(1)
}
process.stdout.write(`components: ${ui.length} shared, all exported, shown and used; legacy sheet ${lines}/${BUDGET} lines\n`)

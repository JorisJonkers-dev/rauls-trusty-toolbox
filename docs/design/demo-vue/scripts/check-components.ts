// SPDX-License-Identifier: GPL-3.0-only
/* Checks that need no browser, run by `pnpm check`:
   1. every shared component (src/ui/Ui*.vue) is exported from src/ui/index.ts and shown in the gallery, so a component
      cannot exist that nobody can look at;
   2. a component the app does not use yet is on the WAITING list (built ahead of the page that will use it); the list
      only shrinks: an entry that is used, or gone, must be taken off;
   3. the legacy sheet does not grow: new styling goes into components (the count only goes down, see BUDGET). */
import { readdirSync, readFileSync, statSync } from 'node:fs'
import { basename, join } from 'node:path'
import process from 'node:process'

const ROOT = new URL('..', import.meta.url).pathname
/* lines of docs/design/demo/src/style.css; lower it when a legacy page is ported, never raise it */
const BUDGET = 1430
/* components that are plumbing, not a look: nothing to show in the gallery */
const NOT_SHOWN = new Set(['LegacyHtml'])
/* shown in no gallery page yet: a debt, take a name off when its gallery entry exists */
const NOT_SHOWN_YET = new Set(['UiMenu', 'UiPage', 'UiPath'])
/* built ahead of the legacy page that will use them: take a name off when a page uses it */
const WAITING = new Set([
  'UiBanner',
  'UiCatGrid',
  'UiChart',
  'UiCheckbox',
  'UiChoice',
  'UiDetail',
  'UiFilterBar',
  'UiHowSteps',
  'UiLegend',
  'UiModPick',
  'UiPager',
  'UiPicture',
  'UiQuestion',
  'UiRunSplit',
  'UiSettings',
  'UiSlider',
  'UiSpark',
  'UiStatTiles',
  'UiTabs',
  'UiTip',
  'UiToast',
  'UiWelcomeMark',
  'UiWindow',
])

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
  if (!NOT_SHOWN.has(name) && !uses(name, index)) errors.push(`${name}: not exported from src/ui/index.ts`)
  const shown = uses(name, gallery)
  if (!shown && !NOT_SHOWN.has(name) && !NOT_SHOWN_YET.has(name)) errors.push(`${name}: not shown in the gallery (src/gallery)`)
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
const lines = read(join(ROOT, '../demo/src/style.css')).split('\n').length - 1
if (lines > BUDGET) errors.push(`legacy style.css has ${lines} lines, over its budget of ${BUDGET}: style the component instead`)

if (errors.length) {
  console.error(errors.join('\n'))
  console.error(`\n${errors.length} problem(s)`)
  process.exit(1)
}
process.stdout.write(`components: ${ui.length} shared, all exported, shown and used; legacy sheet ${lines}/${BUDGET} lines\n`)

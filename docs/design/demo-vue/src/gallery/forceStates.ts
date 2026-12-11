// SPDX-License-Identifier: GPL-3.0-only
/* Gallery only: copies every :hover, :focus-visible and :focus-within rule of the page's style sheets so that it also
   applies inside a .jg-h (hover) or .jg-f (focus) wrapper. The states then show side by side without a second copy of
   any style. */

const STATES: [RegExp, string][] = [
  [/:hover\b/g, '.jg-hx'],
  [/:focus-visible\b/g, '.jg-fx'],
  [/:focus-within\b/g, ':has(.jg-fx)'],
]
/* the control in a wrapper: a list row, a pick row, a select, then the first field or button */
const CONTROL = [
  '.r',
  '.ui-pick-row',
  '.hsel',
  'input',
  'button',
  '[tabindex]',
]

/** Marks the control in every .jg-h and .jg-f wrapper under root, so the copied rules find it. */
export function markStates(root: ParentNode): void {
  for (const [wrap, mark] of [
    ['.jg-h', 'jg-hx'],
    ['.jg-f', 'jg-fx'],
  ] as const) {
    for (const w of root.querySelectorAll(wrap)) {
      const el = CONTROL.map((q) => w.querySelector(q)).find(Boolean)
      el?.classList.add(mark)
    }
  }
}

function copy(sheet: CSSStyleSheet, rules: CSSRuleList): void {
  for (const r of [...rules]) {
    if (r instanceof CSSMediaRule) {
      copy(sheet, r.cssRules)
      continue
    }
    if (!(r instanceof CSSStyleRule) || r.selectorText.includes('jg-')) continue
    for (const [re, to] of STATES) {
      if (!re.test(r.selectorText)) continue
      re.lastIndex = 0
      try {
        sheet.insertRule(`${r.selectorText.replace(re, to)}{${r.style.cssText}}`, sheet.cssRules.length)
      } catch {
        /* a selector the browser does not take after the swap; that state is not shown */
      }
    }
  }
}

let done = false
export function forceStates(): void {
  if (done) return
  done = true
  const own = document.createElement('style')
  document.head.append(own)
  const sheet = own.sheet
  if (!sheet) return
  for (const s of [...document.styleSheets]) {
    if (s === sheet) continue
    try {
      copy(sheet, s.cssRules)
    } catch {
      /* a sheet from another origin cannot be read */
    }
  }
}

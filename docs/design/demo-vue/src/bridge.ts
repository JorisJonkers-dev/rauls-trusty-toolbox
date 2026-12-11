// SPDX-License-Identifier: GPL-3.0-only
/* The bridge to the legacy demo. The legacy script holds the state (S, U, J), the actions (A, IN) and their document-wide
   listeners: a click on any element with data-act runs A[data-act](data-arg), an input with data-in runs IN[data-in].
   Vue components render those same attributes, so they need no event wiring of their own.
   Every legacy render() calls draw(); draw here only bumps the tick, and everything that reads tick() renders again. */
import type { Legacy } from './legacy'
import { nextTick, ref } from 'vue'

const tickRef = ref(0)
/* read inside a computed or a template to run again on every legacy render */
export const tick = (): number => tickRef.value

/* a legacy global by name, through the reader and writer the legacy script defines at its end */
function call(name: '__legacyGet' | '__legacySet', ...args: unknown[]): unknown {
  const f: unknown = Reflect.get(globalThis, name)
  return typeof f === 'function'
    ? f(...args)
    : undefined
}
export const G: Legacy = new Proxy(Object.create(null), {
  /* Vue probes objects for its own markers (__v_isRef and the like): those are never legacy globals */
  get: (_, k) => typeof k === 'string' && !k.startsWith('__v')
    ? call('__legacyGet', k)
    : undefined,
  set: (_, k, v) => {
    if (typeof k === 'string') call('__legacySet', k, v)
    return true
  },
})

export function afterRender(): void {
  const { S, U } = G
  const d = document.documentElement
  d.dataset.hc = S.g.hc ? '1' : '0'
  d.dataset.motion = S.g.motion ? '1' : '0'
  d.dataset.fs = S.g.big ? 'l' : 'm'
  document.querySelectorAll<HTMLInputElement>('[data-val]').forEach((el) => {
    if (el !== document.activeElement && el.value !== el.dataset.val) el.value = el.dataset.val ?? ''
  })
  G.placeMenu()
  G.placeBars()
  const after: unknown = Reflect.get(window, 'afterDraw')
  if (typeof after === 'function') after()
  if (U.focus) {
    const el = document.querySelector<HTMLElement>(`[data-k="${CSS.escape(U.focus)}"]`)
    U.focus = null
    el?.focus()
  }
  if (U.scrollTop) {
    document.querySelector('.mscroll,.wiz')?.scrollTo({ top: 0 })
    U.scrollTop = false
  }
}

export function install(): void {
  Reflect.set(window, 'draw', () => {
    tickRef.value++
    nextTick(afterRender)
  })
}

/* run a legacy action by name, until the store holds it */
export function act(name: string, arg = ''): void {
  G.A[name]?.(arg)
}

/* hand a typed value to a legacy input handler by name, until the store holds it; data is what the handler reads from
   the element's data attributes (data-id) */
export function inp(name: string, value: string, data: Record<string, string> = {}): void {
  const el = document.createElement('input')
  Object.assign(el.dataset, data)
  G.IN[name]?.(value, el)
}

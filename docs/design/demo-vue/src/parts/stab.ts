// SPDX-License-Identifier: GPL-3.0-only
/* What the Stability page reads of the legacy profile: its runs and its versions. */
import { G } from '../bridge'

export interface StabRun {
  vid?: string | null | undefined
  t: number
  ok: boolean
  suite?: string | undefined
  cells: number
  crashes?: number | undefined
  hitches?: number | undefined
  mins?: number | undefined
  where?: string | undefined
  ex?: boolean | undefined
}
export interface StabVersion { id: string; t: number }
export interface StabProf { id: string; name: string; cur: string; stab: StabRun[]; versions: StabVersion[] }

function isProf(x: unknown): x is StabProf {
  return typeof x === 'object' && x !== null && 'id' in x && 'name' in x && 'cur' in x
    && 'stab' in x && Array.isArray(x.stab) && 'versions' in x && Array.isArray(x.versions)
}
/* the active profile, or null before there is one */
export function stabProf(): StabProf | null {
  const p: unknown = G.P()
  return isProf(p)
    ? p
    : null
}
/* the suite of a running test job (rapid or ext) */
export function suiteOf(j: object): string {
  const s: unknown = Reflect.get(j, 'suite')
  return typeof s === 'string'
    ? s
    : 'ext'
}

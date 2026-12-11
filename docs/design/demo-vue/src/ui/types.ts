// SPDX-License-Identifier: GPL-3.0-only
/* shared prop types of the component set */
export interface JobItem { name: string; meta?: string | undefined }
export interface MenuItem {
  head?: string | undefined
  sep?: boolean | undefined
  label?: string | undefined
  icon?: string | undefined
  act?: string | undefined
  arg?: string | undefined
  dis?: boolean | undefined
  cur?: boolean | undefined
  danger?: boolean | undefined
  note?: string | undefined
  title?: string | undefined
}
export interface NavItem { id: string; label: string; icon: string; on?: boolean | undefined; busy?: boolean | undefined; dot?: { sev: 'warn' | 'err'; why: string } | undefined }
export interface NavGroup { head: string; items: NavItem[] }
/* one segment of a bar: its kind (ok, ready, hitch or skip, fail, miss), its size in the bar's total, and a label for the tooltip */
export type BarSeg = [kind: string, size: number, label?: string]
/* the time bar of a job: the caller writes the texts (time.ts has the formats) */
export interface TimeBar {
  label?: string | undefined
  segs?: BarSeg[] | undefined
  total?: number | undefined
  pct?: number | undefined
  left?: string | undefined
  centre?: string | undefined
  right?: string | undefined
  counts?: [icon: string, count: number, label: string, cls?: string][] | undefined
  incomplete?: boolean | undefined
  ind?: boolean | undefined
}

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

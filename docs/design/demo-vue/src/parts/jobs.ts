// SPDX-License-Identifier: GPL-3.0-only
/* Reading the running jobs of the legacy demo, and the time bar a job card shows for one. Call both after tick(). */
import type { Job } from '../legacy'
import type { TimeBar } from '../ui'
import { G } from '../bridge'
import { etaText } from '../ui'

function isJob(x: unknown): x is Job {
  return typeof x === 'object' && x !== null
    && 'p' in x && typeof x.p === 'number' && 'start' in x && typeof x.start === 'number'
}

/* the running job under this key, or null; it is the legacy object itself, which keeps its own time estimate */
export function jobOf(key: string): Job | null {
  const j = G.J[key]
  return isJob(j)
    ? j
    : null
}
/* the bar of a job with named steps: the step on the left, the time left on the right */
export function stepBar(j: Job, step: string): TimeBar {
  const pct = Math.round(j.p * 100)
  return {
    segs: [
      ['ok', pct],
    ],
    total: 100,
    pct,
    left: step,
    right: etaText(G.jobEta(j).left),
  }
}

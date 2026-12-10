/* SPDX-License-Identifier: GPL-3.0-only */
G.section('Status', [
  { label: 'attention dots', html: () => ndot([{ sev: 'warn', text: 'A warning' }]) + ndot([{ sev: 'err', text: 'A problem' }]) + ndot([]) + '<span class="muted">(none renders nothing)</span>', opts: "ndot([{ sev: 'warn' | 'err', text }])" },
  { label: 'tags / pills', html: () => ['', 'ok', 'warn', 'err', 'info', 'acc'].map(k => tag(k || 'neutral', k)).join('') + tag('Bundle', '', 'pin') + tag('Requires TTW', 'warn', 'ttw') + tag('Premium', 'ok', 'star'), opts: "tag(text, kind, icon?)" },
  { label: 'status text (stt)', html: () => ['ok', 'warn', 'fail', 'info', 'off', 'run', 'wait'].map(k => stt(k, k)).join(''), opts: 'stt(kind, text)' },
  { label: 'leading status icons', html: () => `<span class="okc" style="display:inline-flex">${ic('ok', 18)}</span><span class="warnc" style="display:inline-flex">${ic('warn', 18)}</span><span class="errc" style="display:inline-flex">${ic('err', 18)}</span><span class="accc" style="display:inline-flex">${ic('refresh', 18, 'spin')}</span><span class="muted" style="display:inline-flex">${ic('clock', 18)}</span><span class="warnc" style="display:inline-flex">${ic('hand', 18)}</span>`, note: 'ok, warn, err, running, waiting, manual action.' },
  { label: 'count chip', html: () => `<span class="chip">142 GB free</span><span class="cnt">12</span>`, oneOff: 'tab counts, header chips' }
], { group: 'Basics' });

/* SPDX-License-Identifier: GPL-3.0-only */
/* THE list row (approved option A, the Installed row). Every list of mods, plugins, collections, versions, updates, checks, locations
   and downloads is drawn with row(). One builder, one class (.mrow), one grid; a page picks the parts it needs and every row of a list
   passes the same parts so the columns line up.
   Parts, left to right:
     grip   true (draggable: gripAttrs go on the handle) | 'off' (drag disabled, the space stays)
     num    the position
     lead   a status icon or glyph (24px, or lw wide for a short text such as a date)
     name   html; sub: one muted line under it; extra: more lines under it; dim: muted name
     tags   html in a fixed column (width tw)
     meta   [html…] one fixed column each (widths mw), muted text such as version, size, site, date, FPS
     bar    html in a fixed column (width bw): the progress bar
     acts   row actions, buttons (width aw)
     sw     the switch at the end ('' keeps the space, e.g. a locked row)
     menu   the ⋮ button html
     chev   true (expandable) | 'off' (keeps the space)
   Behaviour: act and arg make the row click open; open shows detail; k is the keyboard anchor of the name;
   attrs go on the outer element; cls adds states (dragsrc, curv, moved, dim, sel, locked). */
function rowCols(o) {
  const c = [];
  if (o.grip) c.push('16px');
  if (o.num !== undefined) c.push('30px');
  if (o.lead !== undefined) c.push(o.lw || '24px');
  c.push('minmax(0,1fr)');
  if (o.tags !== undefined) c.push(o.tw || '200px');
  (o.meta || []).forEach((m, i) => c.push((o.mw || [])[i] || '120px'));
  if (o.bar !== undefined) c.push(o.bw || '220px');
  if (o.acts !== undefined) c.push(o.aw || 'max-content');
  if (o.sw !== undefined) c.push('48px');
  if (o.menu !== undefined) c.push('32px');
  if (o.chev) c.push('28px');
  return c.join(' ');
}
function row(o) {
  const open = !!o.open, arg = o.arg === undefined ? '' : esc(String(o.arg));
  const act = o.act ? ` data-act="${o.act}" data-arg="${arg}"` : '';
  const nm = o.act
    ? `<button type="button" class="nm" style="text-align:left${o.dim ? ';color:var(--muted)' : ''}"${act} data-k="${esc(o.k || '')}" aria-expanded="${open}"${o.nameAttrs ? ' ' + o.nameAttrs : ''}>${o.name}</button>`
    : `<span class="nm" style="${o.dim ? 'color:var(--muted)' : ''}"${o.nameAttrs ? ' ' + o.nameAttrs : ''}>${o.name}</span>`;
  const grip = !o.grip ? '' : o.grip === 'off' ? `<span class="grip" style="visibility:hidden">${ic('grip', 16)}</span>` : `<span class="grip" ${o.gripAttrs || ''} title="${esc(o.gripTitle || 'Drag to move. Keyboard: Alt+Up or Alt+Down on the name.')}">${ic('grip', 16)}</span>`;
  const end = (o.tags !== undefined ? `<span class="tg">${o.tags}</span>` : '')
    + (o.meta || []).map(m => `<span class="ver">${m}</span>`).join('')
    + (o.bar !== undefined ? `<span class="rbar">${o.bar}</span>` : '')
    + (o.acts !== undefined ? `<span class="act">${o.acts}</span>` : '')
    + (o.sw !== undefined ? `<span class="swc"${o.swAttrs ? ' ' + o.swAttrs : ''}>${o.sw}</span>` : '')
    + (o.menu !== undefined ? o.menu || '<span></span>' : '')
    + (o.chev === true ? `<button type="button" class="chev ${open ? 'on' : ''}"${act} aria-label="Details for ${esc(o.label || 'this row')}" tabindex="-1">${ic('chev', 16)}</button>` : o.chev ? '<span class="chev"></span>' : '');
  return `<div class="mrow ${open ? 'open' : ''} ${o.cls || ''}" ${o.attrs || ''}><div class="r rc ${o.act ? 'click' : ''}" style="--rc:${rowCols(o)}"${o.act ? ` role="button" tabindex="0" aria-expanded="${open}"${act}` : ''}>${grip}${o.num !== undefined ? `<span class="num">${o.num}</span>` : ''}${o.lead !== undefined ? `<span class="li">${o.lead}</span>` : ''}<div class="nmc">${nm}${o.sub ? `<div class="sub">${o.sub}</div>` : ''}${o.extra || ''}</div><span class="end">${end}</span></div>${open && o.detail ? o.detail : ''}</div>`;
}

/* THE file list of a job card (approved: download job card A). Every item of the run in one list that scrolls; the item that runs now
   has its own bar, the others say Done or Queued; the list scrolls to the running item when it starts (afterDraw).
   items: [{ name, meta, bar }] in run order; cur: the index of the running item. */
function jobFiles(items, cur, label, bw = '260px', mw = '220px') {
  return `<div class="rows jq jscroll" data-cur="${Math.max(0, Math.min(cur, items.length - 1))}" tabindex="0" aria-label="${esc(label)}">${items.map((x, j) =>
    row({ name: x.name, meta: [x.meta || ''], mw: [mw], bw, bar: x.bar, cls: j === cur ? 'jnow' : '' })).join('')}</div>`;
}

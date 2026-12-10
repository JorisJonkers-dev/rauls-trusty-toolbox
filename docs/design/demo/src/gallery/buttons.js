/* SPDX-License-Identifier: GPL-3.0-only */
G.section('Buttons', [
  { label: 'primary', html: () => btn('Install', { k: 'primary' }) + btn('Install', { k: 'primary', icon: 'dl' }) + btn('Install', { k: 'primary', dis: true }), opts: "btn(t, { k: 'primary', icon?, dis? })" },
  { label: 'secondary', html: () => btn('Rebuild', { k: 'sec' }) + btn('Rebuild', { k: 'sec', icon: 'refresh' }) + btn('Rebuild', { k: 'sec', dis: true }) },
  { label: 'ghost', html: () => btn('Cancel', { k: 'ghost' }) + btn('Browse', { k: 'ghost', icon: 'folder' }) + btn('Cancel', { k: 'ghost', dis: true }) },
  { label: 'danger', html: () => btn('Delete…', { k: 'danger' }) + btn('Delete', { k: 'dangerp', icon: 'trash' }) },
  { label: 'compact (28)', html: () => btn('Install', { k: 'sec', cls: 'sm' }) + btn('Download (86)', { k: 'sec', cls: 'sm', icon: 'dl' }) + btn('Show missing', { k: 'ghost', cls: 'sm' }) },
  { label: 'icon only', html: () => btn('', { k: 'ghost', cls: 'icon', icon: 'more', title: 'More actions' }) + btn('', { k: 'sec', cls: 'icon', icon: 'folder', title: 'Browse' }) + btn('', { k: 'ghost', cls: 'icon sm', icon: 'dl', title: 'Download' }) + btn('', { k: 'ghost', cls: 'icon', icon: 'x', dis: true }) },
  { label: 'loading', html: () => btn('Finding…', { k: 'ghost', icon: 'search', busy: true }) },
  { label: 'split (Run ▾)', html: () => `<span class="pacts split">${btn('Run', { k: 'sec', icon: 'play' })}${btn('', { k: 'ghost', cls: 'icon', icon: 'chevd', title: 'Window and settings of the run' })}</span>` },
  { label: 'tab-bar action', block: true, html: () => `<div class="utabs" style="position:static;margin:0"><button type="button" role="tab" aria-selected="true">Updates</button><button type="button" role="tab" aria-selected="false">Folders</button><span class="tabact">${btn('Update all', { k: 'primary', icon: 'dl' })}</span></div>` }
], { group: 'Basics', desc: 'One button system: radius 8, height 32 (28 compact), padding 14 (10), gap 8. Variants never mix sizes.' });

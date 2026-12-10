/* SPDX-License-Identifier: GPL-3.0-only */
G.section('Buttons', [
  { label: 'Install (always with icon; busy state)', html: () => abtn('install') + abtn('install', { busy: true }) + abtn('install', { dis: true }), opts: "abtn('install', { busy?, dis? })" },
  { label: 'Rebuild', html: () => abtn('rebuild') + abtn('rebuild', { busy: true }) + abtn('rebuild', { dis: true }), opts: "abtn('rebuild')" },
  { label: 'Download', html: () => abtn('download') + abtn('download', { busy: true }) + abtn('download', { label: 'Download (86)', cls: 'sm' }), opts: "abtn('download')" },
  { label: 'other actions (one icon each)', html: () => ['update', 'open', 'run', 'cancel', 'stop', 'browse', 'edit', 'find', 'copy', 'undo', 'add', 'retry', 'restore'].map(v => abtn(v, { k: v === 'run' ? 'primary' : 'ghost' })).join(''), opts: 'ACTIONS map: verb -> icon, label, busy label' },
  { label: 'ghost', html: () => btn('Cancel', { k: 'ghost', verb: 'cancel' }) + btn('Browse', { k: 'ghost', verb: 'browse' }) + btn('Cancel', { k: 'ghost', verb: 'cancel', dis: true }) },
  { label: 'delete (the one danger button)', html: () => abtn('delete') + abtn('delete', { busy: true }) + abtn('delete', { dis: true }), opts: "abtn('delete')  // k: danger, icon trash. dangerp is gone." },
  { label: 'compact (28)', html: () => btn('Install', { k: 'sec', cls: 'sm' }) + btn('Download (86)', { k: 'sec', cls: 'sm', icon: 'dl' }) + btn('Show missing', { k: 'ghost', cls: 'sm' }) },
  { label: 'icon only', html: () => btn('', { k: 'ghost', cls: 'icon', icon: 'more', title: 'More actions' }) + btn('', { k: 'sec', cls: 'icon', icon: 'folder', title: 'Browse' }) + btn('', { k: 'ghost', cls: 'icon sm', icon: 'dl', title: 'Download' }) + btn('', { k: 'ghost', cls: 'icon', icon: 'x', dis: true }) },
  { label: 'loading', html: () => btn('Finding…', { k: 'ghost', icon: 'search', busy: true }) + btn('Loading…', { k: 'sec', busy: true, icon: 'refresh' }) },
  { label: 'split (Run with a dropdown)', html: () => `<span class="pacts split">${btn('Run', { k: 'sec', verb: 'run' })}${btn('', { k: 'sec', cls: 'icon', icon: 'chevd', title: 'Window and settings of the run' })}</span>` },
  { label: 'tab-bar action', block: true, html: () => `<div class="utabs" style="position:static;margin:0"><button type="button" role="tab" aria-selected="true">Updates</button><button type="button" role="tab" aria-selected="false">Folders</button><span class="tabact">${btn('Update all', { k: 'primary', icon: 'dl' })}</span></div>` }
], { group: 'Basics', desc: 'One button system: radius 8, height 32 (28 compact), padding 14 (10), gap 8. Variants never mix sizes.' });

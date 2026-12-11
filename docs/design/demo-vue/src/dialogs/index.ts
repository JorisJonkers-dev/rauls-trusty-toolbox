// SPDX-License-Identifier: GPL-3.0-only
/* the dialogs drawn by Vue, by the type the legacy state gives the open dialog; any other type still comes from the legacy
   overlay */
import type { Component } from 'vue'
import CatalogDialog from './CatalogDialog.vue'
import ChangesDialog from './ChangesDialog.vue'
import CollOnDialog from './CollOnDialog.vue'
import ConfirmDialog from './ConfirmDialog.vue'
import DesignNotesDialog from './DesignNotesDialog.vue'
import FolderPicker from './FolderPicker.vue'
import ManualDialog from './ManualDialog.vue'
import NameDialog from './NameDialog.vue'
import NoticeDialog from './NoticeDialog.vue'
import ShortcutsDialog from './ShortcutsDialog.vue'
import TechDialog from './TechDialog.vue'

export const DIALOGS: Record<string, Component> = {
  'folder': FolderPicker,
  'confirm': ConfirmDialog,
  'name': NameDialog,
  'shortcuts': ShortcutsDialog,
  'collOn': CollOnDialog,
  'tech': TechDialog,
  'changed': DesignNotesDialog,
  'changes': ChangesDialog,
  'notice': NoticeDialog,
  'mdw': ManualDialog,
  'ml:catalog': CatalogDialog,
}

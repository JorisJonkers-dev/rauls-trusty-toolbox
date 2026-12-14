// SPDX-License-Identifier: GPL-3.0-only
//! The parts of the design demo (`docs/design/demo-vue/src/parts` and `dialogs`) that pages share and that are not
//! components of their own: each is built from `crate::ui` alone, takes plain data and reports what the person did.

pub mod confirm;
pub mod name;
pub mod nexus_row;
pub mod page_acts;
pub mod rec_snack;

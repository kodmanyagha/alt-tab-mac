// SPDX-License-Identifier: GPL-3.0-or-later

//! Interface texts. Each language is one file (`en.rs`, `tr.rs`, …) with a `text` function that matches every `Key`
//! and a `template` function for texts with a value in them. To add a language: copy `en.rs`, translate it, add the
//! language to `Lang`, `ALL`, `LanguageSetting` and `resolve` in `language.rs`, to `translate.rs`, and its name to
//! `LANGUAGES` in the General settings tab. The compiler reports every text that is still missing.

mod de;
mod en;
mod es;
mod key;
mod language;
mod pt;
mod template;
mod tr;
mod translate;

pub use key::Key;
pub use language::{LanguageSetting, apply, apply_for_tools};
pub use template::Template;
pub use translate::{t, tf};

// SPDX-License-Identifier: GPL-3.0-or-later

use std::env;
use std::sync::atomic::{AtomicU8, Ordering};

use serde::{Deserialize, Serialize};

use crate::macos::locale;

const TOOLS_LANGUAGE_VARIABLE: &str = "ALT_TAB_LANG";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Turkish,
    English,
    German,
    Spanish,
    Portuguese,
}

/// Every language, in the order of the enum's discriminants (`ALL[lang as usize] == lang`).
const ALL: [Lang; 5] = [Lang::Turkish, Lang::English, Lang::German, Lang::Spanish, Lang::Portuguese];

impl Lang {
    /// The ISO 639-1 code, as in the system's preferred languages ("de-DE") and `ALT_TAB_LANG`.
    fn code(self) -> &'static str {
        match self {
            Self::Turkish => "tr",
            Self::English => "en",
            Self::German => "de",
            Self::Spanish => "es",
            Self::Portuguese => "pt",
        }
    }

    fn from_code(code: &str) -> Option<Self> {
        ALL.into_iter().find(|lang| code.starts_with(lang.code()))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LanguageSetting {
    Turkish,
    English,
    German,
    Spanish,
    Portuguese,
    #[default]
    System,
}

static CURRENT: AtomicU8 = AtomicU8::new(Lang::English as u8);

pub fn set(lang: Lang) {
    CURRENT.store(lang as u8, Ordering::Relaxed);
}

pub fn current() -> Lang {
    ALL.get(usize::from(CURRENT.load(Ordering::Relaxed))).copied().unwrap_or(Lang::English)
}

/// Activates the language for the setting. Returns `true` if the language changed.
pub fn apply(setting: LanguageSetting) -> bool {
    let lang = resolve(setting, locale::preferred_language().as_deref());
    let changed = lang != current();
    set(lang);
    changed
}

/// For developer tools: uses `ALT_TAB_LANG=tr|en|de|es|pt` if set, otherwise the setting.
pub fn apply_for_tools(setting: LanguageSetting) {
    let from_environment = env::var(TOOLS_LANGUAGE_VARIABLE).ok().and_then(|code| Lang::from_code(&code));
    match from_environment {
        Some(lang) => set(lang),
        None => {
            apply(setting);
        }
    }
}

/// Resolves the setting against the system's preferred language (e.g. "tr-TR"); unknown languages get English.
pub fn resolve(setting: LanguageSetting, system_language: Option<&str>) -> Lang {
    match setting {
        LanguageSetting::Turkish => Lang::Turkish,
        LanguageSetting::English => Lang::English,
        LanguageSetting::German => Lang::German,
        LanguageSetting::Spanish => Lang::Spanish,
        LanguageSetting::Portuguese => Lang::Portuguese,
        LanguageSetting::System => system_language.and_then(Lang::from_code).unwrap_or(Lang::English),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_language_picks_a_translation_or_english() {
        assert_eq!(resolve(LanguageSetting::System, Some("tr-TR")), Lang::Turkish);
        assert_eq!(resolve(LanguageSetting::System, Some("de-DE")), Lang::German);
        assert_eq!(resolve(LanguageSetting::System, Some("es-419")), Lang::Spanish);
        assert_eq!(resolve(LanguageSetting::System, Some("pt-BR")), Lang::Portuguese);
        assert_eq!(resolve(LanguageSetting::System, Some("fr-FR")), Lang::English);
        assert_eq!(resolve(LanguageSetting::System, None), Lang::English);
    }

    #[test]
    fn every_language_round_trips_through_the_stored_index() {
        for lang in ALL {
            set(lang);
            assert_eq!(current(), lang, "ALL must list the languages in discriminant order");
        }
        set(Lang::English);
    }

    #[test]
    fn explicit_setting_wins_over_system_language() {
        assert_eq!(resolve(LanguageSetting::English, Some("tr-TR")), Lang::English);
        assert_eq!(resolve(LanguageSetting::Turkish, Some("en-US")), Lang::Turkish);
    }
}

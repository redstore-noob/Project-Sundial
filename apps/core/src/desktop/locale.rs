// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use axlauncher_state::LauncherLanguage;

/// Resolves a saved language preference to a supported interface language.
pub fn resolve_language(preferred: LauncherLanguage) -> LauncherLanguage {
    match preferred {
        LauncherLanguage::System => {
            sys_locale::get_locale().map_or(LauncherLanguage::English, locale_language)
        }
        language => language,
    }
}

fn locale_language(locale: String) -> LauncherLanguage {
    let language = locale.split(['-', '_']).next().unwrap_or_default();
    if language.eq_ignore_ascii_case("zh") {
        LauncherLanguage::SimplifiedChinese
    } else {
        LauncherLanguage::English
    }
}

#[cfg(test)]
#[path = "../../../../tests/apps/core/src/desktop/locale.rs"]
mod tests;

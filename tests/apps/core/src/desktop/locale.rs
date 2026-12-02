// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use super::*;

#[test]
fn system_and_explicit_preferences_resolve_to_supported_languages() {
    for (locale, expected) in [
        ("zh-CN", LauncherLanguage::SimplifiedChinese),
        ("zh-TW", LauncherLanguage::SimplifiedChinese),
        ("zh_Hans_CN", LauncherLanguage::SimplifiedChinese),
        ("ZH-cn", LauncherLanguage::SimplifiedChinese),
        ("en-US", LauncherLanguage::English),
        ("ja-JP", LauncherLanguage::English),
        ("", LauncherLanguage::English),
    ] {
        assert_eq!(locale_language(locale.into()), expected, "{locale}");
    }
    for language in [
        LauncherLanguage::English,
        LauncherLanguage::SimplifiedChinese,
    ] {
        assert_eq!(resolve_language(language), language);
    }
}

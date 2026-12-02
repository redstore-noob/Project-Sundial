// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use gpui::TestAppContext;

use super::*;
use crate::i18n::set_language;

#[test]
fn the_language_picker_offers_a_localized_system_default_first() {
    let cx = TestAppContext::single();
    for (language, title) in [
        (LauncherLanguage::English, "Follow system language"),
        (LauncherLanguage::SimplifiedChinese, "跟随系统语言"),
    ] {
        cx.update(|cx| set_language(language, cx));
        let options = cx.update(options);
        assert_eq!(options[0].0, LauncherLanguage::System);
        assert_eq!(options[0].title(), title);
        assert_eq!(options.len(), 3);
    }
    cx.quit();
}

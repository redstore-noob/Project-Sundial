// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use axlauncher_core::desktop::locale::resolve_language;
use axlauncher_core::state::{LauncherLanguage, SettingsData, SettingsOrigin, update_settings};
use axlauncher_core::storage::DataPath;
use axlauncher_ui::prelude::*;
use axlauncher_ui::{
    App, Context, Entity, IndexPath, IntoElement, Label, Select, SelectEvent, SelectItem,
    SelectState, SharedString, Window, rems, v_flex,
};

use crate::i18n::{interpolate, language, set_language, tr};
use crate::palette_for;

use super::super::RootView;

#[derive(Clone)]
pub(in crate::panel) struct LanguageOption(LauncherLanguage, SharedString);

impl SelectItem for LanguageOption {
    type Value = LauncherLanguage;

    fn title(&self) -> SharedString {
        self.1.clone()
    }

    fn value(&self) -> &LauncherLanguage {
        &self.0
    }
}

fn options(cx: &App) -> Vec<LanguageOption> {
    vec![
        LanguageOption(
            LauncherLanguage::System,
            tr(cx, "settings.launcher-language.system").into(),
        ),
        LanguageOption(LauncherLanguage::English, "English".into()),
        LanguageOption(LauncherLanguage::SimplifiedChinese, "简体中文".into()),
    ]
}

pub(in crate::panel) type LanguagePicker = Entity<SelectState<Vec<LanguageOption>>>;

impl RootView {
    pub(in crate::panel) fn new_language_picker(
        selected: LauncherLanguage,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> LanguagePicker {
        let options = options(cx);
        let index = options.iter().position(|option| option.0 == selected);
        let picker = cx.new(|cx| SelectState::new(options, index.map(IndexPath::new), window, cx));
        cx.subscribe_in(&picker, window, Self::launcher_language_confirmed)
            .detach();
        picker
    }

    fn launcher_language_confirmed(
        &mut self,
        _: &LanguagePicker,
        event: &SelectEvent<Vec<LanguageOption>>,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let SelectEvent::Confirm(Some(selected)) = event else {
            return;
        };
        self.save_launcher_language(*selected, window, cx);
    }

    pub(in crate::panel) fn render_language_picker(&self, cx: &App) -> impl IntoElement + use<> {
        let label = tr(cx, "settings.launcher-language.label");
        v_flex().gap_1().child(Label::new(label).text_sm()).child(
            Select::new(&self.language_picker)
                .id("launcher-language")
                .accessibility_label(label)
                .w_48()
                .menu_width(rems(12.))
                .disabled(self.settings_readonly()),
        )
    }

    fn save_launcher_language(
        &mut self,
        selected: LauncherLanguage,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let unchanged = self
            .settings
            .as_ref()
            .is_some_and(|settings| settings.launcher_language() == selected);
        if self.settings_readonly() || unchanged {
            return;
        }
        let Some(paths) = self.paths.as_ref() else {
            return;
        };
        match update_settings(paths.path(DataPath::Root), |data| {
            data.set_launcher_language(selected)
        }) {
            Ok(saved) => self.apply_language_save(saved, window, cx),
            Err(error) => {
                let previous = self
                    .settings
                    .as_ref()
                    .map_or(LauncherLanguage::default(), |settings| {
                        settings.launcher_language()
                    });
                self.apply_launcher_language(previous, window, cx);
                self.environment_feedback.show_error(interpolate(
                    tr(cx, "settings.launcher-language.save-error"),
                    &[("error", &error.to_string())],
                ));
            }
        }
        cx.notify();
    }

    fn apply_language_save(
        &mut self,
        saved: SettingsData,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(previous) = &self.settings else {
            return;
        };
        self.game_language.sync_saved(
            previous.default_game_language(),
            saved.default_game_language(),
            window,
            cx,
        );
        if self.theme == previous.theme() && self.theme != saved.theme() {
            self.theme = saved.theme();
            palette_for(self.theme).apply(cx);
        }
        if previous.memory() != saved.memory()
            || previous.use_fallen_proxy() != saved.use_fallen_proxy()
        {
            self.invalidate_inspection();
        }
        let selected = saved.launcher_language();
        self.set_settings(Some(saved), cx);
        self.origin = Some(SettingsOrigin::Stored);
        self.environment_feedback.clear();
        self.apply_launcher_language(selected, window, cx);
        self.reload_sources(window, cx);
    }

    pub(in crate::panel) fn apply_launcher_language(
        &mut self,
        selected: LauncherLanguage,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let resolved = resolve_language(selected);
        self.sync_language_picker(selected, window, cx);
        if language(cx) == resolved {
            return;
        }
        set_language(resolved, cx);
        let root_placeholder = tr(cx, "settings.data-directory.label");
        self.root_input.update(cx, |input, cx| {
            input.set_placeholder(root_placeholder, window, cx);
        });
        self.download_sources.refresh_language(window, cx);
        self.profile_creation.update(cx, |form, cx| {
            form.refresh_language(window, cx);
        });
        self.discover
            .update(cx, |view, cx| view.refresh_kind_picker(window, cx));
    }

    fn sync_language_picker(&self, selected: LauncherLanguage, window: &mut Window, cx: &mut App) {
        self.language_picker.update(cx, |picker, cx| {
            picker.set_items(options(cx), window, cx);
            if picker.selected_value() != Some(&selected) {
                picker.set_selected_value(&selected, window, cx);
            }
            cx.notify();
        });
    }
}

#[cfg(test)]
#[path = "../../../../../tests/apps/frontend/src/panel/environment/language.rs"]
mod tests;

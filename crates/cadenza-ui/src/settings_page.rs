//! Settings: applying them to the running window, and the page that edits them. Every change is
//! applied at once and written to the one settings file.

use cadenza_core::i18n::{self, Lang, t};
use cadenza_core::services::SettingsStore;
use cadenza_core::settings::{Language, Settings, Theme};
use gpui::{Context, Div, ElementId, Entity, Stateful, Subscription, Window, div, prelude::*, px};
use gpui_component::input::{Input, InputEvent, InputState};

use crate::shell::{Shell, color, icon, row, sync_editor_theme};
use crate::theme::{self, Palette};

/// The open settings page: text fields live here while it is shown.
pub struct SettingsPage {
    fields: Vec<(&'static str, Entity<InputState>)>,
    _subs: Vec<Subscription>,
}

/// Names of languages are shown in the language itself, so they are not translated.
const LANGUAGES: [(Language, &str); 2] = [
    (Language::En, "English"),
    (Language::PtBr, "Português (Brasil)"),
];

impl Shell {
    pub fn dark(&self) -> bool {
        self.settings.get().theme == Theme::Dark
    }

    /// Pushes the current settings into the running window.
    pub fn apply_settings(&mut self, window: Option<&mut Window>, cx: &mut Context<Self>) {
        let s = self.settings.get();
        i18n::set_lang(match s.language {
            Language::En => Lang::En,
            Language::PtBr => Lang::PtBr,
        });
        gpui_component::Theme::global_mut(cx).mono_font_family = s.editor_font.clone().into();
        sync_editor_theme(s.theme == Theme::Dark, window, cx);
        cx.notify();
    }

    /// Edits the settings, applies them at once and saves. A failed save is shown, not hidden.
    pub fn change_settings(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        edit: impl FnOnce(&mut Settings),
    ) {
        let mut new = self.settings.get().clone();
        edit(&mut new);
        if new == *self.settings.get() {
            return; // blur or Enter without a change must not rewrite the file
        }
        self.settings_error = self
            .settings
            .set(new)
            .err()
            .map(|e| format!("{} {e}", t("settings.failed")));
        self.apply_settings(Some(window), cx);
    }

    pub fn toggle_settings_page(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.settings_page.take().is_some() {
            cx.notify();
            return;
        }
        let s = self.settings.get().clone();
        let ls = |lang: &str| s.language_servers.get(lang).cloned().unwrap_or_default();
        let values = [
            ("editor_font", s.editor_font.clone()),
            ("ui_font", s.ui_font.clone()),
            ("csharp", ls("csharp")),
            ("fsharp", ls("fsharp")),
        ];
        let mut fields = Vec::new();
        let mut subs = Vec::new();
        for (key, value) in values {
            let input = cx.new(|cx| InputState::new(window, cx).default_value(value));
            subs.push(cx.subscribe_in(
                &input,
                window,
                move |this, state, ev: &InputEvent, window, cx| {
                    if matches!(ev, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                        let v = state.read(cx).value().trim().to_string();
                        this.change_settings(window, cx, |s| match key {
                            "editor_font" => s.editor_font = v,
                            "ui_font" => s.ui_font = v,
                            lang => {
                                s.language_servers.insert(lang.to_string(), v);
                            }
                        });
                    }
                },
            ));
            fields.push((key, input));
        }
        self.settings_page = Some(SettingsPage {
            fields,
            _subs: subs,
        });
        cx.notify();
    }

    pub fn render_settings(&self, p: &Palette, cx: &mut Context<Self>) -> Div {
        let s = self.settings.get().clone();
        let chip = |id: ElementId, label: String, active: bool| -> Stateful<Div> {
            div()
                .id(id)
                .px(px(theme::PAD_WIDE))
                .py(px(theme::PAD_Y))
                .rounded(px(theme::CORNER))
                .border_1()
                .border_color(color(if active { p.accent } else { p.border }))
                .when(active, |d| d.bg(color(p.selection)))
                .cursor_pointer()
                .child(label)
        };
        let line = |label: &str, control: Div| -> Div {
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(theme::GAP))
                .child(
                    div()
                        .w(px(theme::SETTINGS_LABEL_WIDTH))
                        .child(t(label).to_string()),
                )
                .child(control)
        };
        let chips = || div().flex().flex_row().gap(px(theme::GAP_TIGHT));
        let on_off = |id: &'static str,
                      value: bool,
                      set: fn(&mut Settings, bool),
                      cx: &mut Context<Self>| {
            chips().children([true, false].map(|v| {
                chip(
                    (id, v as usize).into(),
                    t(if v { "settings.on" } else { "settings.off" }).to_string(),
                    value == v,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.change_settings(window, cx, |s| set(s, v))
                }))
            }))
        };
        let field = |key: &str| -> Div {
            let input = self.settings_page.as_ref().and_then(|pg| {
                pg.fields
                    .iter()
                    .find(|(k, _)| *k == key)
                    .map(|(_, e)| e.clone())
            });
            div()
                .w(px(theme::SETTINGS_FIELD_WIDTH))
                .children(input.map(|i| Input::new(&i)))
        };
        let hint = |key: &str| {
            div()
                .text_color(color(p.text_muted))
                .child(t(key).to_string())
        };

        let theme_chips = chips().children(
            [
                (Theme::Dark, "settings.theme.dark"),
                (Theme::Light, "settings.theme.light"),
            ]
            .map(|(th, label)| {
                chip(
                    ("theme", th as usize).into(),
                    t(label).to_string(),
                    s.theme == th,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.change_settings(window, cx, |s| s.theme = th)
                }))
            }),
        );
        let lang_chips = chips().children(LANGUAGES.map(|(lang, name)| {
            chip(
                ("lang", lang as usize).into(),
                name.to_string(),
                s.language == lang,
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.change_settings(window, cx, |s| s.language = lang)
            }))
        }));

        div()
            .flex()
            .flex_col()
            .gap(px(theme::GAP))
            .p(px(theme::PAD_WIDE))
            .child(
                row(p)
                    .child(icon("sliders-horizontal", p.text))
                    .child(t("settings.title").to_string())
                    .child(div().flex_1())
                    .child(
                        div()
                            .id("settings-close")
                            .cursor_pointer()
                            .child(icon("x", p.text_muted))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.toggle_settings_page(window, cx)
                            })),
                    ),
            )
            .child(line("settings.theme", theme_chips))
            .child(line("settings.language", lang_chips))
            .child(line(
                "settings.menu",
                on_off("menu", s.menu_visible, |s, v| s.menu_visible = v, cx),
            ))
            .child(line(
                "settings.ligatures",
                on_off("lig", s.ligatures, |s, v| s.ligatures = v, cx),
            ))
            .child(line(
                "settings.prefer_igpu",
                on_off(
                    "igpu",
                    s.prefer_integrated_gpu,
                    |s, v| s.prefer_integrated_gpu = v,
                    cx,
                ),
            ))
            .child(hint("settings.restart"))
            .child(line("settings.editor_font", field("editor_font")))
            .child(line("settings.ui_font", field("ui_font")))
            .child(hint("settings.enter_to_apply"))
            .child(line(
                "settings.animations",
                on_off("anim", s.animations, |s, v| s.animations = v, cx),
            ))
            .child(line(
                "settings.low_resource",
                on_off(
                    "lowres",
                    s.low_resource_mode,
                    |s, v| s.low_resource_mode = v,
                    cx,
                ),
            ))
            .child(line("settings.ls.csharp", field("csharp")))
            .child(line("settings.ls.fsharp", field("fsharp")))
            .child(hint("settings.later"))
    }
}

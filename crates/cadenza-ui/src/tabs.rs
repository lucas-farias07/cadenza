//! Editor tabs: open files, switch, close (with an inline confirmation, no popup), save.
//! Text, version and dirty state belong to `Documents`; the editor widget only shows and edits
//! a copy and reports every change back.

use std::path::Path;

use cadenza_core::document::{DocId, Documents};
use cadenza_core::i18n::t;
use cadenza_core::services::{DocumentStore, SettingsStore};
use cadenza_core::sys::StdFs;
use gpui::{
    Context, Div, Entity, Focusable, FontFeatures, Subscription, Window, div, prelude::*, px,
};
use gpui_component::input::{Editor, EditorState, InputEvent};

use crate::shell::{Shell, color, icon, row, tab};
use crate::theme::{self, Palette};

pub struct OpenTab {
    id: DocId,
    editor: Entity<EditorState>,
    _changes: Subscription,
}

pub struct Tabs {
    docs: Documents<StdFs>,
    open: Vec<OpenTab>,
    active: Option<DocId>,
    /// A dirty tab the user asked to close; the confirmation bar is showing for it.
    confirm: Option<DocId>,
    /// Quit was asked while files have unsaved changes; the quit confirmation bar is showing.
    quit_confirm: bool,
    /// Last open or save failure, for the status bar.
    pub error: Option<String>,
}

impl Default for Tabs {
    fn default() -> Self {
        Self {
            docs: Documents::new(StdFs),
            open: Vec::new(),
            active: None,
            confirm: None,
            quit_confirm: false,
            error: None,
        }
    }
}

impl Tabs {
    fn any_dirty(&self) -> bool {
        self.docs
            .open_ids()
            .into_iter()
            .any(|id| self.docs.is_dirty(id))
    }

    /// The file in the active tab.
    pub fn active_path(&self) -> Option<&Path> {
        self.active.and_then(|id| self.docs.path(id))
    }

    fn name(&self, id: DocId) -> String {
        self.docs
            .path(id)
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default()
    }
}

fn language_for(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()) {
        Some("cs") => "csharp",
        _ => "text",
    }
}

/// Until the large-file mode exists (M10 plan), the editor refuses anything bigger.
const MAX_OPEN_BYTES: u64 = 10 * 1024 * 1024;

impl Shell {
    pub fn open_file(&mut self, path: &Path, window: &mut Window, cx: &mut Context<Self>) {
        // The same file reached through a symlink or `./` must not open twice.
        let path = &std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        // A FIFO or device would hang the UI thread; a huge file would eat memory.
        let refuse = match std::fs::metadata(path) {
            Ok(m) if !m.is_file() => Some("open.not_file"),
            Ok(m) if m.len() > MAX_OPEN_BYTES => Some("open.too_big"),
            _ => None,
        };
        if let Some(key) = refuse {
            self.tabs.error = Some(format!("{} {}", t(key), path.display()));
            cx.notify();
            return;
        }
        let id = match self.tabs.docs.open(path) {
            Ok(id) => id,
            Err(e) => {
                self.tabs.error = Some(format!("{} {}: {e}", t("open.failed"), path.display()));
                cx.notify();
                return;
            }
        };
        self.tabs.error = None;
        if !self.tabs.open.iter().any(|o| o.id == id) {
            let text = self.tabs.docs.text(id).unwrap_or_default().to_string();
            let lang = language_for(path);
            let editor = cx.new(|cx| {
                EditorState::new(window, cx)
                    .language(lang)
                    .line_number(true)
                    .default_value(text)
            });
            let changes = cx.subscribe(&editor, move |this, ed, ev: &InputEvent, cx| {
                if matches!(ev, InputEvent::Change) {
                    let text = ed.read(cx).value().to_string();
                    this.tabs.docs.edit(id, text);
                    cx.notify();
                }
            });
            self.tabs.open.push(OpenTab {
                id,
                editor,
                _changes: changes,
            });
        }
        self.activate(id, window, cx);
    }

    fn activate(&mut self, id: DocId, window: &mut Window, cx: &mut Context<Self>) {
        if !self.tabs.open.iter().any(|o| o.id == id) {
            return;
        }
        self.tabs.active = Some(id);
        if let Some(o) = self.tabs.open.iter().find(|o| o.id == id) {
            window.focus(&o.editor.read(cx).focus_handle(cx), cx);
        }
        cx.notify();
    }

    pub fn save_doc(&mut self, id: DocId, cx: &mut Context<Self>) -> bool {
        match self.tabs.docs.save(id) {
            Ok(()) => true,
            Err(e) => {
                self.tabs.error = Some(format!("{} {}: {e}", t("save.failed"), self.tabs.name(id)));
                cx.notify();
                false
            }
        }
    }

    pub fn save_active(&mut self, cx: &mut Context<Self>) {
        if let Some(id) = self.tabs.active {
            self.tabs.error = None;
            self.save_doc(id, cx);
            cx.notify();
        }
    }

    pub fn save_all(&mut self, cx: &mut Context<Self>) {
        self.tabs.error = None;
        for id in self.tabs.docs.open_ids() {
            if self.tabs.docs.is_dirty(id) && !self.save_doc(id, cx) {
                break;
            }
        }
        cx.notify();
    }

    /// Quit (menu, Ctrl+Q or window close): at once if nothing is unsaved, else ask first.
    /// Returns whether the app may close now.
    pub fn allow_close(&mut self, cx: &mut Context<Self>) -> bool {
        if self.tabs.any_dirty() {
            self.tabs.quit_confirm = true;
            cx.notify();
            false
        } else {
            true
        }
    }

    /// Closes at once if clean; otherwise shows the inline confirmation.
    pub fn request_close(&mut self, id: DocId, window: &mut Window, cx: &mut Context<Self>) {
        if self.tabs.docs.is_dirty(id) {
            self.tabs.confirm = Some(id);
            self.activate(id, window, cx);
        } else {
            self.close(id, window, cx);
        }
    }

    pub fn request_close_active(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(id) = self.tabs.active {
            self.request_close(id, window, cx);
        }
    }

    fn close(&mut self, id: DocId, window: &mut Window, cx: &mut Context<Self>) {
        let at = self.tabs.open.iter().position(|o| o.id == id);
        self.tabs.open.retain(|o| o.id != id);
        self.tabs.docs.close(id);
        if self.tabs.confirm == Some(id) {
            self.tabs.confirm = None;
        }
        if self.tabs.active == Some(id) {
            let next = at.and_then(|i| {
                self.tabs
                    .open
                    .get(i.min(self.tabs.open.len().saturating_sub(1)))
            });
            match next.map(|o| o.id) {
                Some(n) => self.activate(n, window, cx),
                None => {
                    self.tabs.active = None;
                    window.focus(&self.focus, cx);
                }
            }
        }
        cx.notify();
    }

    pub fn render_editor(&self, p: &Palette, cx: &mut Context<Self>) -> Div {
        if self.settings_page.is_some() {
            return div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .bg(color(p.pane))
                .child(self.render_settings(p, cx));
        }
        let strip = self
            .tabs
            .open
            .iter()
            .fold(row(p).gap(px(theme::GAP_TIGHT)), |strip, o| {
                let id = o.id;
                let dirty = self.tabs.docs.is_dirty(id);
                let title = if dirty {
                    format!("{} \u{25cf}", self.tabs.name(id))
                } else {
                    self.tabs.name(id)
                };
                let close = div()
                    .id(("tab-close", id_num(id)))
                    .child(icon("x", p.text_muted))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        cx.stop_propagation();
                        this.request_close(id, window, cx);
                    }));
                strip.child(
                    tab(
                        ("tab", id_num(id)),
                        p,
                        None,
                        title.into(),
                        self.tabs.active == Some(id),
                    )
                    .on_click(cx.listener(move |this, _, window, cx| this.activate(id, window, cx)))
                    .child(close),
                )
            });
        let confirm =
            self.tabs.confirm.map(|id| {
                let button = |key: &'static str, label: &'static str| {
                    div().id(key).cursor_pointer().child(t(label).to_string())
                };
                row(p)
                    .child(format!("{} {}?", t("tab.confirm"), self.tabs.name(id)))
                    .child(button("confirm-save", "tab.save").on_click(cx.listener(
                        move |this, _, window, cx| {
                            if this.save_doc(id, cx) {
                                this.close(id, window, cx);
                            }
                        },
                    )))
                    .child(button("confirm-discard", "tab.discard").on_click(
                        cx.listener(move |this, _, window, cx| this.close(id, window, cx)),
                    ))
                    .child(button("confirm-cancel", "tab.cancel").on_click(cx.listener(
                        |this, _, _, cx| {
                            this.tabs.confirm = None;
                            cx.notify();
                        },
                    )))
            });
        let quit_bar = self.tabs.quit_confirm.then(|| {
            let button = |key: &'static str, label: &'static str| {
                div().id(key).cursor_pointer().child(t(label).to_string())
            };
            row(p)
                .child(t("quit.confirm").to_string())
                .child(
                    button("quit-save", "quit.save").on_click(cx.listener(|this, _, _, cx| {
                        this.save_all(cx);
                        if !this.tabs.any_dirty() {
                            cx.quit();
                        }
                    })),
                )
                .child(
                    button("quit-discard", "quit.discard")
                        .on_click(cx.listener(|_, _, _, cx| cx.quit())),
                )
                .child(button("quit-cancel", "tab.cancel").on_click(cx.listener(
                    |this, _, _, cx| {
                        this.tabs.quit_confirm = false;
                        cx.notify();
                    },
                )))
        });
        let body = match self
            .tabs
            .active
            .and_then(|id| self.tabs.open.iter().find(|o| o.id == id))
        {
            Some(o) => div()
                .flex_1()
                .min_h_0()
                .overflow_hidden()
                .child(Editor::new(&o.editor).bordered(false).size_full()),
            None => div()
                .p(px(theme::PAD_WIDE))
                .text_color(color(p.text_muted))
                .child(t("editor.empty").to_string()),
        };
        let body = if self.settings.get().ligatures {
            body
        } else {
            body.font_features(FontFeatures::disable_ligatures())
        };
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .bg(color(p.pane))
            .child(strip)
            .children(quit_bar)
            .children(confirm)
            .child(body)
    }
}

fn id_num(id: DocId) -> usize {
    id.number() as usize
}

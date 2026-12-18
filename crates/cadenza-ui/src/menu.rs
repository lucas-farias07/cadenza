//! The menu bar, and the one place every command (menu, toolbar, shortcut) is carried out.

use cadenza_core::PRODUCT_NAME;
use cadenza_core::i18n::t;
use cadenza_core::services::SettingsStore;
use cadenza_core::settings::Theme;
use gpui::{Context, Div, MouseButton, PathPromptOptions, Window, deferred, div, prelude::*, px};
use gpui_component::input;

use crate::shell::{Shell, color, row};
use crate::theme::{self, Palette};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Cmd {
    OpenSolution,
    Save,
    SaveAll,
    CloseTab,
    Quit,
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    SelectAll,
    ToggleMenu,
    ToggleTheme,
    Settings,
    Build,
    Run,
    Debug,
    Stop,
    About,
}

struct Item {
    label: &'static str,
    /// Shown right-aligned; must match the binding in `actions.rs` (editor shortcuts are the
    /// editor widget's own).
    shortcut: &'static str,
    cmd: Cmd,
}

const fn item(label: &'static str, shortcut: &'static str, cmd: Cmd) -> Item {
    Item {
        label,
        shortcut,
        cmd,
    }
}

const MENUS: &[(&str, &[Item])] = &[
    (
        "menu.file",
        &[
            item("cmd.open_solution", "Ctrl+O", Cmd::OpenSolution),
            item("cmd.save", "Ctrl+S", Cmd::Save),
            item("cmd.save_all", "Ctrl+Shift+S", Cmd::SaveAll),
            item("cmd.close_tab", "Ctrl+W", Cmd::CloseTab),
            item("cmd.quit", "Ctrl+Q", Cmd::Quit),
        ],
    ),
    (
        "menu.edit",
        &[
            item("cmd.undo", "Ctrl+Z", Cmd::Undo),
            item("cmd.redo", "Ctrl+Y", Cmd::Redo),
            item("cmd.cut", "Ctrl+X", Cmd::Cut),
            item("cmd.copy", "Ctrl+C", Cmd::Copy),
            item("cmd.paste", "Ctrl+V", Cmd::Paste),
            item("cmd.select_all", "Ctrl+A", Cmd::SelectAll),
        ],
    ),
    (
        "menu.view",
        &[
            item("cmd.toggle_menu", "Ctrl+Shift+M", Cmd::ToggleMenu),
            item("cmd.toggle_theme", "Ctrl+Shift+T", Cmd::ToggleTheme),
        ],
    ),
    (
        "menu.build",
        &[
            item("toolbar.build", "Ctrl+Shift+B", Cmd::Build),
            item("toolbar.run", "Ctrl+F5", Cmd::Run),
        ],
    ),
    (
        "menu.debug",
        &[
            item("toolbar.debug", "F5", Cmd::Debug),
            item("toolbar.stop", "Shift+F5", Cmd::Stop),
        ],
    ),
    (
        "menu.tools",
        &[item("cmd.settings", "Ctrl+,", Cmd::Settings)],
    ),
    ("menu.help", &[item("cmd.about", "", Cmd::About)]),
];

impl Shell {
    pub fn run_cmd(&mut self, cmd: Cmd, window: &mut Window, cx: &mut Context<Self>) {
        self.open_menu = None;
        self.menu_peek = false;
        self.note = None;
        let editor_action =
            |window: &mut Window, cx: &mut Context<Self>, a: Box<dyn gpui::Action>| {
                window.dispatch_action(a, cx)
            };
        match cmd {
            Cmd::OpenSolution => self.pick_solution(cx),
            Cmd::Save => self.save_active(cx),
            Cmd::SaveAll => self.save_all(cx),
            Cmd::CloseTab => self.request_close_active(window, cx),
            Cmd::Quit => {
                if self.allow_close(cx) {
                    cx.quit()
                }
            }
            Cmd::Undo => editor_action(window, cx, Box::new(input::Undo)),
            Cmd::Redo => editor_action(window, cx, Box::new(input::Redo)),
            Cmd::Cut => editor_action(window, cx, Box::new(input::Cut)),
            Cmd::Copy => editor_action(window, cx, Box::new(input::Copy)),
            Cmd::Paste => editor_action(window, cx, Box::new(input::Paste)),
            Cmd::SelectAll => editor_action(window, cx, Box::new(input::SelectAll)),
            Cmd::ToggleMenu => {
                self.change_settings(window, cx, |s| s.menu_visible = !s.menu_visible)
            }
            Cmd::ToggleTheme => {
                let dark = self.dark();
                self.change_settings(window, cx, |s| {
                    s.theme = if dark { Theme::Light } else { Theme::Dark }
                });
            }
            Cmd::Settings => self.toggle_settings_page(window, cx),
            // Build and run arrive in milestone 2, debugging in 6: say so instead of doing nothing.
            Cmd::Build | Cmd::Run | Cmd::Debug | Cmd::Stop => {
                self.note = Some(t("status.not_yet").to_string());
            }
            Cmd::About => {
                self.note = Some(format!(
                    "{PRODUCT_NAME} {} - GPL-3.0",
                    env!("CARGO_PKG_VERSION")
                ));
            }
        }
        cx.notify();
    }

    /// Asks the system file picker for a .sln or .slnx and loads it.
    fn pick_solution(&mut self, cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });
        cx.spawn(async move |this, cx| {
            // Cancelled = nothing happens. A picker that cannot open (no file-chooser portal) says so.
            let result = match picked.await {
                Ok(Ok(Some(paths))) => paths.into_iter().next().ok_or(None),
                Ok(Ok(None)) | Err(_) => Err(None),
                Ok(Err(e)) => Err(Some(e.to_string())),
            };
            this.update(cx, |this, cx| match result {
                Ok(path) => this.load_solution(path, cx),
                Err(Some(e)) => {
                    this.note = Some(format!("{} {e}", t("open.picker_failed")));
                    cx.notify();
                }
                Err(None) => {}
            })
            .ok();
        })
        .detach();
    }

    /// The menu bar: always when `menu_visible`, or while Alt was tapped (`menu_peek`).
    pub fn render_menu_bar(&self, p: &Palette, cx: &mut Context<Self>) -> Option<Div> {
        if !(self.settings.get().menu_visible || self.menu_peek) {
            return None;
        }
        let titles = MENUS.iter().enumerate().map(|(i, (title, items))| {
            let open = self.open_menu == Some(i);
            let mut d = div()
                .id(("menu", i))
                .relative()
                .px(px(theme::PAD_X))
                .cursor_pointer()
                .child(t(title).to_string())
                .on_click(cx.listener(move |this, _, _, cx| {
                    // A click outside the dropdown already closed it; this one opens it again.
                    this.open_menu = Some(i);
                    cx.notify();
                }));
            if open {
                d = d.bg(color(p.selection)).child(deferred(
                    div()
                        .absolute()
                        .top_full()
                        .left_0()
                        .min_w(px(theme::MENU_MIN_WIDTH))
                        .py(px(theme::PAD_Y))
                        .bg(color(p.pane))
                        .border(px(theme::BORDER_WIDTH))
                        .border_color(color(p.border))
                        .occlude()
                        .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                            this.open_menu = None;
                            cx.notify();
                        }))
                        .children(items.iter().enumerate().map(|(j, it)| {
                            let cmd = it.cmd;
                            div()
                                .id(("menu-item", i * 100 + j))
                                .flex()
                                .flex_row()
                                .gap(px(theme::GAP))
                                .px(px(theme::PAD_WIDE))
                                .py(px(theme::PAD_Y))
                                .cursor_pointer()
                                .hover(|d| d.bg(color(p.selection)))
                                .child(div().flex_1().child(t(it.label).to_string()))
                                .child(div().text_color(color(p.text_muted)).child(it.shortcut))
                                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.run_cmd(cmd, window, cx)
                                }))
                        })),
                ));
            }
            d
        });
        Some(row(p).gap(px(theme::PAD_X)).children(titles))
    }
}

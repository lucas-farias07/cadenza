//! The main window. Milestone 0: dummy data, real layout and theme.

use std::ops::Range;

use std::path::PathBuf;

use cadenza_core::explorer::{Explorer, Kind, Row};
use cadenza_core::i18n::t;
use cadenza_core::services::{SettingsStore, SolutionService};
use cadenza_core::settings::FileSettings;
use cadenza_core::solution::{Dotnet, Solution, SolutionError};
use cadenza_core::sys::StdProcess;
use cadenza_core::sys::{StdFs, settings_path};
use gpui::{
    AnyElement, Context, ElementId, Hsla, IntoElement, Render, SharedString, Window, div,
    prelude::*, px, rgb, svg, uniform_list,
};

use crate::actions::*;
use crate::menu::Cmd;
use crate::settings_page::SettingsPage;
use crate::tabs::Tabs;
use crate::theme::{self, DARK, LIGHT, Palette};

/// The .NET SDK `dotnet` reports, found in the background at start-up.
enum Sdk {
    Checking,
    Version(String),
    Missing,
    /// `dotnet` is there but failed (message from dotnet).
    Failed(String),
}

#[derive(Clone, Copy, PartialEq)]
enum BottomTab {
    Errors,
    Output,
}

pub struct Shell {
    pub(crate) tabs: Tabs,
    /// Keeps keyboard shortcuts working when no editor has the focus.
    pub(crate) focus: gpui::FocusHandle,
    pub(crate) settings: FileSettings<StdFs>,
    /// Why settings could not be read or saved, for the status bar.
    pub(crate) settings_error: Option<String>,
    pub(crate) settings_page: Option<SettingsPage>,
    pub(crate) open_menu: Option<usize>,
    /// Alt was tapped while the menu bar is hidden: show it until a command runs or Esc.
    pub(crate) menu_peek: bool,
    /// A short message for the status bar (e.g. "Not available yet.").
    pub(crate) note: Option<String>,
    bottom: BottomTab,
    software: bool,
    /// What the explorer shows: nothing, a message (loading or an error), or the tree.
    explorer: Option<Explorer>,
    rows: Vec<Row>,
    selected: Option<PathBuf>,
    /// Loading or error text for the status bar.
    solution_note: Option<String>,
    solution: Option<Solution>,
    load_id: u64,
    sdk: Sdk,
    /// `--debug`: start-up time and frame-time readout. Off by default; no timers, it only
    /// updates when something else makes the window redraw.
    debug: Option<Debug>,
}

struct Debug {
    started: std::time::Instant,
    last_frame: Option<std::time::Instant>,
    frame_ms: f32,
}

impl Shell {
    pub fn new(
        software: bool,
        debug: Option<std::time::Instant>,
        solution: Option<PathBuf>,
        cx: &mut Context<Self>,
    ) -> Self {
        let settings = FileSettings::load(StdFs, settings_path().unwrap_or_default());
        let settings_error = settings
            .load_problem
            .as_ref()
            .map(|p| format!("{} {p}", t("settings.ignored")));
        let mut this = Self {
            tabs: Tabs::default(),
            focus: cx.focus_handle(),
            explorer: None,
            rows: Vec::new(),
            selected: None,
            solution_note: None,
            solution: None,
            load_id: 0,
            sdk: Sdk::Checking,
            settings,
            settings_error,
            settings_page: None,
            open_menu: None,
            menu_peek: false,
            note: None,
            bottom: BottomTab::Errors,
            software,
            debug: debug.map(|started| Debug {
                started,
                last_frame: None,
                frame_ms: 0.0,
            }),
        };
        this.apply_settings(None, cx);
        this.find_sdk(cx);
        if let Some(path) = solution {
            this.load_solution(path, cx);
        }
        this
    }

    /// Asks `dotnet --version` on a background thread; no SDK is a plain message, not an error.
    fn find_sdk(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async { Dotnet::new(StdProcess).sdk_version() })
                .await;
            this.update(cx, |this, cx| {
                this.sdk = match result {
                    Ok(v) => Sdk::Version(v),
                    Err(SolutionError::DotnetMissing) => Sdk::Missing,
                    Err(SolutionError::Dotnet(m)) => Sdk::Failed(m),
                    Err(SolutionError::Io(e)) => Sdk::Failed(e.to_string()),
                };
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Reads the solution on a background thread; the window stays responsive meanwhile.
    pub(crate) fn load_solution(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.load_id += 1;
        let load_id = self.load_id;
        self.solution_note = Some(t("solution.loading").to_string());
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move { Dotnet::new(StdProcess).load(&path) })
                .await;
            this.update(cx, |this, cx| {
                // A newer load was started meanwhile; this result is stale.
                if this.load_id != load_id {
                    return;
                }
                match result {
                    Ok(solution) => {
                        let explorer = Explorer::new(&solution);
                        this.solution = Some(solution);
                        this.rows = explorer.rows();
                        this.explorer = Some(explorer);
                        this.solution_note = None;
                    }
                    Err(SolutionError::DotnetMissing) => {
                        this.solution_note = Some(t("solution.dotnet_missing").to_string());
                    }
                    Err(SolutionError::Dotnet(msg)) => {
                        this.solution_note = Some(format!("{} {msg}", t("solution.failed")));
                    }
                    Err(SolutionError::Io(e)) => {
                        this.solution_note = Some(format!("{} {e}", t("solution.failed")));
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn click_row(&mut self, i: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(row) = self.rows.get(i).cloned() else {
            return;
        };
        self.selected = Some(row.path.clone());
        if row.kind != Kind::File
            && let Some(e) = &mut self.explorer
        {
            e.toggle(&row.path);
            self.rows = e.rows();
        }
        if row.kind == Kind::File {
            self.open_file(&row.path, window, cx);
        }
        cx.notify();
    }

    fn palette(&self) -> &'static Palette {
        if self.dark() { &DARK } else { &LIGHT }
    }
}

/// The editor widget has its own theme; make it follow ours (light/dark and the main colours).
pub(crate) fn sync_editor_theme(dark: bool, window: Option<&mut Window>, cx: &mut gpui::App) {
    use gpui_component::{Theme, ThemeMode};
    Theme::change(
        if dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        },
        window,
        cx,
    );
    let p = if dark { &DARK } else { &LIGHT };
    let colors = &mut Theme::global_mut(cx).colors;
    colors.background = color(p.pane);
    colors.foreground = color(p.text);
    colors.muted_foreground = color(p.text_muted);
    colors.border = color(p.border);
    colors.caret = color(p.text);
    colors.selection = color(p.selection);
}

pub(crate) fn color(hex: u32) -> Hsla {
    rgb(hex).into()
}

pub(crate) fn icon(name: &'static str, hex: u32) -> impl IntoElement {
    svg()
        .path(format!("icons/{name}.svg"))
        .size(px(theme::ICON_SIZE))
        .flex_none()
        .text_color(color(hex))
}

pub(crate) fn row(p: &Palette) -> gpui::Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(theme::GAP))
        .px(px(theme::PAD_X))
        .py(px(theme::PAD_Y))
        .border_b(px(theme::BORDER_WIDTH))
        .border_color(color(p.border))
}

/// A tab: icon + title, blue marker on top when active.
pub(crate) fn tab(
    id: impl Into<ElementId>,
    p: &Palette,
    icon_name: Option<&'static str>,
    title: SharedString,
    active: bool,
) -> gpui::Stateful<gpui::Div> {
    let mut d = div()
        .id(id)
        .flex()
        .flex_row()
        .items_center()
        .gap(px(theme::GAP_TIGHT))
        .px(px(theme::PAD_WIDE))
        .border_t(px(theme::TAB_MARKER))
        .border_color(if active {
            color(p.accent)
        } else {
            color(p.pane)
        })
        .cursor_pointer();
    if active {
        d = d.bg(color(p.pane));
    }
    if let Some(name) = icon_name {
        d = d.child(icon(name, p.text_muted));
    }
    d.child(title)
}

fn button(
    id: &'static str,
    p: &Palette,
    icon_name: &'static str,
    label: Option<&'static str>,
) -> gpui::Stateful<gpui::Div> {
    let mut d = div()
        .id(id)
        .flex()
        .flex_row()
        .items_center()
        .gap(px(theme::GAP_TIGHT))
        .cursor_pointer()
        .child(icon(icon_name, p.text));
    if let Some(label) = label {
        d = d.child(t(label).to_string());
    }
    d
}

impl Render for Shell {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(d) = &mut self.debug {
            let now = std::time::Instant::now();
            match d.last_frame {
                None => eprintln!(
                    "cadenza: first frame after {:?}",
                    now.duration_since(d.started)
                ),
                Some(last) => d.frame_ms = now.duration_since(last).as_secs_f32() * 1000.0,
            }
            d.last_frame = Some(now);
        }
        let p = self.palette();

        let menu = self.render_menu_bar(p, cx);

        let tool = |id: &'static str,
                    icon_name: &'static str,
                    label: Option<&'static str>,
                    cmd: Cmd,
                    cx: &mut Context<Self>| {
            button(id, p, icon_name, label)
                .on_click(cx.listener(move |this, _, window, cx| this.run_cmd(cmd, window, cx)))
        };
        let toolbar = row(p)
            .child(tool("tb-menu", "menu", None, Cmd::ToggleMenu, cx))
            .child(tool(
                "tb-build",
                "hammer",
                Some("toolbar.build"),
                Cmd::Build,
                cx,
            ))
            .child(tool("tb-run", "play", Some("toolbar.run"), Cmd::Run, cx))
            .child(tool(
                "tb-debug",
                "bug",
                Some("toolbar.debug"),
                Cmd::Debug,
                cx,
            ))
            .child(tool(
                "tb-stop",
                "square",
                Some("toolbar.stop"),
                Cmd::Stop,
                cx,
            ))
            .child(div().flex_1())
            .child(tool(
                "tb-settings",
                "sliders-horizontal",
                None,
                Cmd::Settings,
                cx,
            ))
            .child(tool(
                "tb-theme",
                if self.dark() { "sun" } else { "moon" },
                None,
                Cmd::ToggleTheme,
                cx,
            ));

        let tree = uniform_list(
            "tree",
            self.rows.len(),
            cx.processor(move |this, range: Range<usize>, _, cx| {
                let p = this.palette();
                range
                    .map(|i| {
                        let r = &this.rows[i];
                        let icon_name = match (r.kind, r.expanded) {
                            (Kind::File, _) => "file-code",
                            (Kind::BrokenProject, _) => "triangle-alert",
                            (_, true) => "chevron-down",
                            (_, false) => "chevron-right",
                        };
                        let mut d =
                            div()
                                .id(("tree-row", i))
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(theme::GAP_TIGHT))
                                .pl(px(r.depth as f32 * theme::TREE_INDENT))
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.click_row(i, window, cx)
                                }))
                                .child(icon(icon_name, p.text_muted))
                                .child(r.name.clone());
                        if this.selected.as_ref() == Some(&r.path) {
                            d = d.bg(color(p.selection));
                        }
                        d
                    })
                    .collect::<Vec<_>>()
            }),
        )
        .flex_1();
        let tree_empty = self.explorer.is_none().then(|| {
            div()
                .p(px(theme::PAD_X))
                .text_color(color(p.text_muted))
                .child(match &self.solution_note {
                    Some(n) => n.clone(),
                    None => t("tree.empty").to_string(),
                })
        });

        let left = div()
            .flex()
            .flex_col()
            .w(px(theme::LEFT_PANE_WIDTH))
            .flex_none()
            .bg(color(p.pane))
            .border_r(px(theme::BORDER_WIDTH))
            .border_color(color(p.border))
            .child(
                row(p)
                    .gap(px(theme::GAP_TIGHT))
                    .child(tab(
                        "lt-files",
                        p,
                        Some("files"),
                        t("tab.files").to_string().into(),
                        true,
                    ))
                    .child(tab(
                        "lt-git",
                        p,
                        Some("git-branch"),
                        t("tab.git").to_string().into(),
                        false,
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .p(px(theme::PAD_X))
                    .children(self.explorer.is_some().then_some(tree))
                    .children(tree_empty),
            );

        let editor = self.render_editor(p, cx);

        let bottom_tabs = row(p)
            .gap(px(theme::GAP_TIGHT))
            .child(
                tab(
                    "bt-errors",
                    p,
                    Some("triangle-alert"),
                    t("tab.errors").to_string().into(),
                    self.bottom == BottomTab::Errors,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.bottom = BottomTab::Errors;
                    cx.notify();
                })),
            )
            .child(
                tab(
                    "bt-output",
                    p,
                    Some("terminal"),
                    t("tab.output").to_string().into(),
                    self.bottom == BottomTab::Output,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.bottom = BottomTab::Output;
                    cx.notify();
                })),
            );
        let bottom_body: AnyElement = div()
            .p(px(theme::PAD_X))
            .text_color(color(p.text_muted))
            .child(if self.bottom == BottomTab::Errors {
                t("problems.none").to_string()
            } else {
                String::new()
            })
            .into_any_element();
        let bottom = div()
            .flex()
            .flex_col()
            .flex_none()
            .h(px(theme::BOTTOM_PANEL_HEIGHT))
            .bg(color(p.pane))
            .border_t(px(theme::BORDER_WIDTH))
            .border_color(color(p.border))
            .child(bottom_tabs)
            .child(bottom_body);

        let status = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(theme::GAP))
            .px(px(theme::PAD_WIDE))
            .py(px(theme::PAD_Y))
            .bg(color(p.status_bg))
            .text_color(color(p.status_text))
            .child(t("status.ready").to_string())
            .children(self.note.clone())
            .children(self.tabs.error.clone())
            .children(self.settings_error.clone())
            .children(self.solution_note.clone())
            .children(self.software.then(|| t("gpu.software.warning").to_string()))
            .child(div().flex_1())
            .children(self.debug.as_ref().map(|d| format!("{:.1} ms", d.frame_ms)))
            .child(icon("circle-x", p.status_text))
            // Counts stay 0 until builds report problems (milestone 2).
            .child("0")
            .child(icon("triangle-alert", p.status_text))
            .child("0")
            .children(self.language_label())
            .child(match &self.sdk {
                Sdk::Checking => String::new(),
                Sdk::Version(v) => format!(".NET {v}"),
                Sdk::Missing => t("status.no_sdk").to_string(),
                Sdk::Failed(m) => format!("dotnet: {}", m.lines().next().unwrap_or_default()),
            });

        div()
            .key_context("Shell")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, ev: &gpui::KeyDownEvent, _, cx| {
                if ev.keystroke.key == "escape" && (this.menu_peek || this.open_menu.is_some()) {
                    this.menu_peek = false;
                    this.open_menu = None;
                    cx.notify();
                }
            }))
            .on_modifiers_changed(
                cx.listener(|this, ev: &gpui::ModifiersChangedEvent, _, cx| {
                    // Alt alone shows a hidden menu bar for a moment.
                    // Alt alone, not Alt+Tab or Alt+another modifier.
                    let alt_only = ev.modifiers.alt
                        && !ev.modifiers.control
                        && !ev.modifiers.shift
                        && !ev.modifiers.platform;
                    if alt_only && !this.settings.get().menu_visible && !this.menu_peek {
                        this.menu_peek = true;
                        cx.notify();
                    }
                }),
            )
            .on_action(cx.listener(|this, _: &OpenSolution, window, cx| {
                this.run_cmd(Cmd::OpenSolution, window, cx)
            }))
            .on_action(
                cx.listener(|this, _: &Save, window, cx| this.run_cmd(Cmd::Save, window, cx)),
            )
            .on_action(
                cx.listener(|this, _: &SaveAll, window, cx| this.run_cmd(Cmd::SaveAll, window, cx)),
            )
            .on_action(
                cx.listener(|this, _: &CloseTab, window, cx| {
                    this.run_cmd(Cmd::CloseTab, window, cx)
                }),
            )
            .on_action(
                cx.listener(|this, _: &Quit, window, cx| this.run_cmd(Cmd::Quit, window, cx)),
            )
            .on_action(cx.listener(|this, _: &ToggleMenu, window, cx| {
                this.run_cmd(Cmd::ToggleMenu, window, cx)
            }))
            .on_action(cx.listener(|this, _: &ToggleTheme, window, cx| {
                this.run_cmd(Cmd::ToggleTheme, window, cx)
            }))
            .on_action(cx.listener(|this, _: &OpenSettings, window, cx| {
                this.run_cmd(Cmd::Settings, window, cx)
            }))
            .on_action(
                cx.listener(|this, _: &Build, window, cx| this.run_cmd(Cmd::Build, window, cx)),
            )
            .on_action(cx.listener(|this, _: &Run, window, cx| this.run_cmd(Cmd::Run, window, cx)))
            .on_action(cx.listener(|this, _: &StartDebugging, window, cx| {
                this.run_cmd(Cmd::Debug, window, cx)
            }))
            .on_action(
                cx.listener(|this, _: &Stop, window, cx| this.run_cmd(Cmd::Stop, window, cx)),
            )
            .flex()
            .flex_col()
            .size_full()
            .bg(color(p.background))
            .text_color(color(p.text))
            .font_family(self.settings.get().ui_font.clone())
            .text_size(px(theme::FONT_SIZE_UI))
            .children(menu)
            .child(toolbar)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .w_full()
                    .min_w_0()
                    .min_h_0()
                    .child(left)
                    .child(editor),
            )
            .child(bottom)
            .child(status)
    }
}

impl Shell {
    /// "C# 14" for the file in the active tab, from the project that contains it.
    fn language_label(&self) -> Option<String> {
        let file = self.tabs.active_path()?;
        let project = self
            .solution
            .as_ref()?
            .projects
            .iter()
            .find(|p| p.files.binary_search(&file.to_path_buf()).is_ok())?;
        project.csharp_label(file)
    }
}

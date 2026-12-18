//! The main window. Milestone 0: dummy data, real layout and theme.

use std::ops::Range;

use cadenza_core::i18n::t;
use gpui::{
    AnyElement, Context, ElementId, Hsla, IntoElement, Render, SharedString, Window, div,
    prelude::*, px, rgb, svg, uniform_list,
};

use crate::theme::{self, DARK, LIGHT, Palette};

struct TreeRow {
    depth: usize,
    icon: &'static str,
    name: &'static str,
}

const TREE: &[TreeRow] = &[
    TreeRow {
        depth: 0,
        icon: "files",
        name: "Shop.slnx",
    },
    TreeRow {
        depth: 1,
        icon: "chevron-down",
        name: "Shop.Api",
    },
    TreeRow {
        depth: 2,
        icon: "folder",
        name: "Services",
    },
    TreeRow {
        depth: 3,
        icon: "file-code",
        name: "OrderService.cs",
    },
    TreeRow {
        depth: 2,
        icon: "file-code",
        name: "Program.cs",
    },
    TreeRow {
        depth: 1,
        icon: "chevron-right",
        name: "Shop.Tests",
    },
];
const SELECTED_ROW: usize = 3;

// Dummy data until the model exists (milestone 1+): not translated, see docs/architecture.md.
const DUMMY_TABS: [&str; 2] = ["OrderService.cs", "Program.cs"];
const DUMMY_DIAGNOSTIC: &str = "CS0219: 'retries' is assigned but its value is never used";
const DUMMY_DIAGNOSTIC_AT: &str = "OrderService.cs:10";
const DUMMY_COUNTS: [&str; 2] = ["0", "1"];
const DUMMY_STATUS: [&str; 2] = ["C# 14", ".NET 10"];

const CODE: &[&str] = &[
    "namespace Shop.Api.Services;",
    "",
    "public class OrderService",
    "{",
    "    // editor with line numbers and syntax colours",
    "}",
];

#[derive(Clone, Copy, PartialEq)]
enum BottomTab {
    Errors,
    Output,
}

pub struct Shell {
    dark: bool,
    menu_visible: bool,
    bottom: BottomTab,
    software: bool,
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
    pub fn new(software: bool, debug: Option<std::time::Instant>) -> Self {
        Self {
            dark: true,
            menu_visible: true,
            bottom: BottomTab::Errors,
            software,
            debug: debug.map(|started| Debug {
                started,
                last_frame: None,
                frame_ms: 0.0,
            }),
        }
    }

    fn palette(&self) -> &'static Palette {
        if self.dark { &DARK } else { &LIGHT }
    }
}

fn color(hex: u32) -> Hsla {
    rgb(hex).into()
}

fn icon(name: &'static str, hex: u32) -> impl IntoElement {
    svg()
        .path(format!("icons/{name}.svg"))
        .size(px(theme::ICON_SIZE))
        .flex_none()
        .text_color(color(hex))
}

fn row(p: &Palette) -> gpui::Div {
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
fn tab(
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

        let menu = self.menu_visible.then(|| {
            row(p).children(
                [
                    "menu.file",
                    "menu.edit",
                    "menu.view",
                    "menu.build",
                    "menu.debug",
                    "menu.tools",
                    "menu.help",
                ]
                .map(|k| div().child(t(k).to_string())),
            )
        });

        let toolbar = row(p)
            .child(
                button("tb-menu", p, "menu", None).on_click(cx.listener(|this, _, _, cx| {
                    this.menu_visible = !this.menu_visible;
                    cx.notify();
                })),
            )
            .child(button("tb-build", p, "hammer", Some("toolbar.build")))
            .child(button("tb-run", p, "play", Some("toolbar.run")))
            .child(button("tb-debug", p, "bug", Some("toolbar.debug")))
            .child(button("tb-stop", p, "square", Some("toolbar.stop")))
            .child(div().flex_1())
            .child(
                button("tb-theme", p, if self.dark { "sun" } else { "moon" }, None).on_click(
                    cx.listener(|this, _, _, cx| {
                        this.dark = !this.dark;
                        cx.notify();
                    }),
                ),
            );

        let tree = uniform_list(
            "tree",
            TREE.len(),
            cx.processor(move |this, range: Range<usize>, _, _| {
                let p = this.palette();
                range
                    .map(|i| {
                        let r = &TREE[i];
                        let mut d = div()
                            .id(("tree-row", i))
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(theme::GAP_TIGHT))
                            .pl(px(r.depth as f32 * theme::TREE_INDENT))
                            .child(icon(r.icon, p.text_muted))
                            .child(r.name);
                        if i == SELECTED_ROW {
                            d = d.bg(color(p.selection));
                        }
                        d
                    })
                    .collect::<Vec<_>>()
            }),
        )
        .flex_1();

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
                    .child(tree),
            );

        let code = div()
            .flex()
            .flex_col()
            .flex_1()
            .p(px(theme::PAD_WIDE))
            .children(CODE.iter().enumerate().map(|(i, line)| {
                div()
                    .flex()
                    .flex_row()
                    .gap(px(theme::CODE_GAP))
                    .child(
                        div()
                            .w(px(theme::LINE_NUMBER_WIDTH))
                            .text_color(color(p.text_muted))
                            .child((i + 1).to_string()),
                    )
                    .child(div().font_family(crate::fonts::CODE_FAMILY).child(*line))
            }));
        let editor = div()
            .flex()
            .flex_col()
            .flex_1()
            .bg(color(p.pane))
            .child(
                row(p)
                    .gap(px(theme::GAP_TIGHT))
                    .child(tab("et-order", p, None, DUMMY_TABS[0].into(), true))
                    .child(tab("et-program", p, None, DUMMY_TABS[1].into(), false)),
            )
            .child(code);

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
        let bottom_body: AnyElement = if self.bottom == BottomTab::Errors {
            row(p)
                .border_b_0()
                .child(icon("triangle-alert", p.warning))
                .child(DUMMY_DIAGNOSTIC)
                .child(
                    div()
                        .ml_auto()
                        .text_color(color(p.text_muted))
                        .child(DUMMY_DIAGNOSTIC_AT),
                )
                .into_any_element()
        } else {
            div()
                .p(px(theme::PAD_X))
                .child(t("output.build_started").to_string())
                .into_any_element()
        };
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
            .children(self.software.then(|| t("gpu.software.warning").to_string()))
            .child(div().flex_1())
            .children(self.debug.as_ref().map(|d| format!("{:.1} ms", d.frame_ms)))
            .child(icon("circle-x", p.status_text))
            .child(DUMMY_COUNTS[0])
            .child(icon("triangle-alert", p.status_text))
            .child(DUMMY_COUNTS[1])
            .child(DUMMY_STATUS[0])
            .child(DUMMY_STATUS[1]);

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(color(p.background))
            .text_color(color(p.text))
            .font_family(crate::fonts::UI_FAMILY)
            .text_size(px(theme::FONT_SIZE_UI))
            .children(menu)
            .child(toolbar)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .min_h_0()
                    .child(left)
                    .child(editor),
            )
            .child(bottom)
            .child(status)
    }
}

//! `cadenza-app --font-check`: draws the M0 font samples (ligatures on/off, pt-BR accents, a long
//! F# pipeline, CJK fallback) in both fonts so they can be inspected by eye. Never runs unasked.

use gpui::{
    App, Bounds, Context, FontFeatures, SharedString, TaskExt, Window, WindowBounds, WindowOptions,
    div, prelude::*, px, rgb, size,
};
use gpui_platform::application;

use crate::fonts::{self, CODE_FAMILY, UI_FAMILY};
use crate::theme::{self, LIGHT};

const SAMPLES: &[(&str, &str)] = &[
    (
        "operators",
        "|> -> <- => != >= <= :: ?? === <> </> ++ -- /* */",
    ),
    (
        "F# pipeline",
        "let r = items |> List.filter (fun x -> x % 2 = 0) |> List.map (fun x -> x * 2) |> List.sum // soma dos pares",
    ),
    (
        "pt-BR",
        "Ação, coração, não, você, pingüim, ÇÃO, ÉÊÔ — açúcar, órgão, às",
    ),
    ("CJK fallback", "日本語 中文 한국어 → ✓"),
];

struct Check;

impl Render for Check {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let mut root = div()
            .flex()
            .flex_col()
            .gap(px(theme::GAP_TIGHT))
            .p(px(theme::CODE_GAP))
            .size_full()
            .bg(rgb(LIGHT.pane))
            .text_color(rgb(LIGHT.text));
        for (family, size_px) in [
            (CODE_FAMILY, theme::FONT_SIZE_SAMPLE),
            (UI_FAMILY, theme::FONT_SIZE_SAMPLE),
        ] {
            for (ligatures, features) in [
                ("ligatures ON", FontFeatures::default()),
                ("ligatures OFF", FontFeatures::disable_ligatures()),
            ] {
                root = root.child(
                    div()
                        .mt(px(theme::PAD_WIDE))
                        .text_size(px(theme::FONT_SIZE_SMALL))
                        .text_color(rgb(LIGHT.text_muted))
                        .child(format!("{family} — {ligatures}")),
                );
                for (name, text) in SAMPLES {
                    root = root.child(
                        div()
                            .font_family(SharedString::from(family))
                            .font_features(features.clone())
                            .text_size(px(size_px))
                            .child(format!("{name}: {text}")),
                    );
                }
            }
        }
        root
    }
}

pub fn run() {
    application()
        .with_assets(crate::assets::Assets)
        .run(|cx: &mut App| {
            fonts::register(cx);
            let bounds = Bounds::centered(
                None,
                size(
                    px(theme::FONT_CHECK_WINDOW.0),
                    px(theme::FONT_CHECK_WINDOW.1),
                ),
                cx,
            );
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                |_, cx| cx.new(|_| Check),
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}

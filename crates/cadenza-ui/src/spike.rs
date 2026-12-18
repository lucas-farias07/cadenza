//! Milestone 0 editor spike (`cadenza-app --editor-spike [FILE|generate:N]`): opens a large C#
//! file in gpui-component's code editor, drives scrolling and typing, and prints frame timings.
//! A measurement tool, not a feature; it never runs unless asked.

use std::time::{Duration, Instant};

use gpui::{
    App, Bounds, Context, Entity, SharedString, TaskExt, Window, WindowBounds, WindowOptions,
    prelude::*, px, size,
};
use gpui_component::{
    Root,
    input::{Editor, EditorState, Position},
};
use gpui_platform::application;

const SCROLL_FRAMES: usize = 300;
const TYPE_FRAMES: usize = 100;

#[derive(PartialEq)]
enum Phase {
    Warm(u32),
    Scroll,
    Type,
}

struct Spike {
    editor: Entity<EditorState>,
    phase: Phase,
    last: Instant,
    scroll_ms: Vec<f64>,
    type_ms: Vec<f64>,
    lines: usize,
    started: Instant,
    first_frame: Option<Duration>,
}

impl Spike {
    fn tick(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let now = Instant::now();
        let dt = now.duration_since(self.last).as_secs_f64() * 1000.0;
        self.last = now;
        if self.first_frame.is_none() {
            self.first_frame = Some(now.duration_since(self.started));
        }
        match self.phase {
            Phase::Warm(0) => {
                let line = (self.lines / 2) as u32;
                self.editor.update(cx, |e, cx| {
                    e.set_cursor_position(Position::new(line, 4), window, cx)
                });
                self.phase = Phase::Scroll;
            }
            Phase::Warm(n) => self.phase = Phase::Warm(n - 1),
            Phase::Scroll => {
                self.scroll_ms.push(dt);
                if self.scroll_ms.len() > SCROLL_FRAMES {
                    self.phase = Phase::Type;
                } else {
                    self.editor.update(cx, |e, cx| e.scroll_by_y_f64(60.0, cx));
                }
            }
            Phase::Type => {
                self.type_ms.push(dt);
                if self.type_ms.len() > TYPE_FRAMES {
                    self.report();
                    // Leave the window open for a screenshot when asked.
                    if std::env::var_os("CADENZA_SPIKE_HOLD").is_none() {
                        cx.quit();
                    }
                    return;
                }
                self.editor.update(cx, |e, cx| e.insert("x", window, cx));
            }
        }
        cx.notify();
        let this = cx.entity();
        window.on_next_frame(move |window, cx| this.update(cx, |s, cx| s.tick(window, cx)));
    }

    fn report(&self) {
        let stats = |name: &str, v: &[f64]| {
            let mut v: Vec<f64> = v.iter().copied().skip(1).collect();
            v.sort_by(|a, b| a.total_cmp(b));
            let at = |p: f64| v[((v.len() - 1) as f64 * p) as usize];
            eprintln!(
                "{name}: n={} p50={:.1}ms p95={:.1}ms max={:.1}ms",
                v.len(),
                at(0.5),
                at(0.95),
                v[v.len() - 1]
            );
        };
        eprintln!(
            "first frame after window open: {:?}",
            self.first_frame.unwrap_or_default()
        );
        stats("scroll frame interval", &self.scroll_ms);
        stats("insert -> next frame", &self.type_ms);
        let rss = std::fs::read_to_string("/proc/self/status")
            .ok()
            .and_then(|s| {
                s.lines()
                    .find(|l| l.starts_with("VmRSS"))
                    .map(str::to_owned)
            });
        eprintln!("{}", rss.unwrap_or_default());
    }
}

impl Render for Spike {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Editor::new(&self.editor).h(px(700.)).bordered(false)
    }
}

/// A plausible C# file: namespaces, attributes, generics, LINQ, strings, comments.
fn generate_csharp(lines: usize) -> String {
    let mut s = String::with_capacity(lines * 40);
    s.push_str("using System;\nusing System.Linq;\nusing System.Collections.Generic;\n\nnamespace Shop.Generated;\n\n");
    let mut n = 0;
    while s.lines().count() < lines {
        n += 1;
        s.push_str(&format!(
            "/// <summary>Service number {n}.</summary>\n[Serializable]\npublic class Service{n} : IDisposable\n{{\n    private readonly Dictionary<string, List<int>> _cache = new();\n\n    public async Task<int> ComputeAsync(IEnumerable<int> items, CancellationToken ct = default)\n    {{\n        // sum of the even items, doubled\n        var total = items.Where(x => x % 2 == 0).Select(x => x * 2).Sum();\n        if (total > 1000) throw new InvalidOperationException($\"too big: {{total}}\");\n        await Task.Delay(10, ct);\n        return total;\n    }}\n\n    public void Dispose() => _cache.Clear();\n}}\n\n"
        ));
    }
    s
}

pub fn run(arg: Option<String>) {
    let started = Instant::now();
    let text: SharedString = match arg.as_deref() {
        Some(a) if a.starts_with("generate:") => {
            generate_csharp(a[9..].parse().expect("generate:<lines>")).into()
        }
        Some(path) => std::fs::read_to_string(path)
            .expect("cannot read file")
            .into(),
        None => generate_csharp(50_000).into(),
    };
    let lines = text.lines().count();
    eprintln!(
        "spike: {lines} lines, {} bytes, prepared in {:?}",
        text.len(),
        started.elapsed()
    );
    application()
        .with_assets(crate::assets::Assets)
        .run(move |cx: &mut App| {
            gpui_component::init(cx);
            let bounds = Bounds::centered(None, size(px(1100.), px(700.)), cx);
            let opened = Instant::now();
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                move |window, cx| {
                    let editor = cx.new(|cx| {
                        EditorState::new(window, cx)
                            .language("csharp")
                            .line_number(true)
                            .default_value(text)
                    });
                    eprintln!("spike: editor state built in {:?}", opened.elapsed());
                    let spike = cx.new(|cx| {
                        let this = cx.entity();
                        window.on_next_frame(move |window, cx| {
                            this.update(cx, |s: &mut Spike, cx| s.tick(window, cx))
                        });
                        Spike {
                            editor,
                            phase: Phase::Warm(10),
                            last: Instant::now(),
                            scroll_ms: Vec::new(),
                            type_ms: Vec::new(),
                            lines,
                            started: opened,
                            first_frame: None,
                        }
                    });
                    cx.new(|cx| Root::new(spike, window, cx))
                },
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}

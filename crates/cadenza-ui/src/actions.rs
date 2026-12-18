//! Keyboard actions and their default shortcuts. Every toolbar and menu command has one; the
//! shortcut text shown in menus comes from `menu.rs`, keep the two in step.

use gpui::{App, KeyBinding, actions};

actions!(
    cadenza,
    [
        OpenSolution,
        Save,
        SaveAll,
        CloseTab,
        Quit,
        ToggleMenu,
        ToggleTheme,
        OpenSettings,
        Build,
        Run,
        StartDebugging,
        Stop,
    ]
);

pub fn bind(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("ctrl-o", OpenSolution, None),
        KeyBinding::new("ctrl-s", Save, None),
        KeyBinding::new("ctrl-shift-s", SaveAll, None),
        KeyBinding::new("ctrl-w", CloseTab, None),
        KeyBinding::new("ctrl-q", Quit, None),
        KeyBinding::new("ctrl-shift-m", ToggleMenu, None),
        KeyBinding::new("ctrl-shift-t", ToggleTheme, None),
        KeyBinding::new("ctrl-,", OpenSettings, None),
        KeyBinding::new("ctrl-shift-b", Build, None),
        KeyBinding::new("ctrl-f5", Run, None),
        KeyBinding::new("f5", StartDebugging, None),
        KeyBinding::new("shift-f5", Stop, None),
    ]);
}

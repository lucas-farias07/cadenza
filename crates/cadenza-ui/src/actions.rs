//! Keyboard actions and their default shortcuts. Every toolbar action gets one here.

use gpui::{App, KeyBinding, actions};

actions!(cadenza, [Save, SaveAll, CloseTab, OpenSettings]);

pub fn bind(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("ctrl-s", Save, None),
        KeyBinding::new("ctrl-shift-s", SaveAll, None),
        KeyBinding::new("ctrl-w", CloseTab, None),
        KeyBinding::new("ctrl-,", OpenSettings, None),
    ]);
}

//! Fonts embedded in the binary (SIL OFL, see /fonts): the same look on every distro.

use std::borrow::Cow;

use gpui::App;

pub const UI_FAMILY: &str = "Inter";
pub const CODE_FAMILY: &str = "Cascadia Code";

const FILES: &[&[u8]] = &[
    include_bytes!("../../../fonts/inter/Inter-Regular.ttf"),
    include_bytes!("../../../fonts/inter/Inter-Bold.ttf"),
    include_bytes!("../../../fonts/cascadia-code/CascadiaCode-Regular.ttf"),
    include_bytes!("../../../fonts/cascadia-code/CascadiaCode-Bold.ttf"),
    include_bytes!("../../../fonts/cascadia-code/CascadiaCode-Italic.ttf"),
];

/// A failure here leaves the system fonts in use; it is logged, never fatal.
pub fn register(cx: &App) {
    if let Err(e) = cx
        .text_system()
        .add_fonts(FILES.iter().map(|f| Cow::Borrowed(*f)).collect())
    {
        eprintln!("cadenza: could not register bundled fonts: {e}");
    }
}

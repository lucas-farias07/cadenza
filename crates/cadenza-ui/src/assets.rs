//! Icons embedded in the binary (Lucide, ISC licence, see assets/icons/LICENSE-LUCIDE).
//! Only the icons the UI uses are listed, so the binary does not carry the whole catalogue.

use std::borrow::Cow;

use gpui::{AssetSource, SharedString};

macro_rules! icons {
    ($($name:literal),* $(,)?) => {
        const ICONS: &[(&str, &[u8])] = &[
            $((concat!("icons/", $name, ".svg"), include_bytes!(concat!("../assets/icons/", $name, ".svg")))),*
        ];
    };
}

icons!(
    "menu",
    "x",
    "sliders-horizontal",
    "hammer",
    "play",
    "bug",
    "square",
    "moon",
    "sun",
    "files",
    "git-branch",
    "folder",
    "folder-open",
    "file-code",
    "circle-x",
    "triangle-alert",
    "terminal",
    "chevron-right",
    "chevron-down",
);

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        Ok(ICONS
            .iter()
            .find(|(p, _)| *p == path)
            .map(|(_, b)| Cow::Borrowed(*b)))
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        Ok(ICONS
            .iter()
            .filter(|(p, _)| p.starts_with(path))
            .map(|(p, _)| (*p).into())
            .collect())
    }
}

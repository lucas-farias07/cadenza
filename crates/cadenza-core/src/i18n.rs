//! The one translation layer. Every UI string is a key looked up here; English is the default.
//! A missing key shows the key itself (visible, never a panic); the tests keep both tables in step.

use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    En,
    PtBr,
}

static CURRENT: AtomicU8 = AtomicU8::new(0);

pub fn set_lang(lang: Lang) {
    CURRENT.store(lang as u8, Ordering::Relaxed);
}

pub fn lang() -> Lang {
    if CURRENT.load(Ordering::Relaxed) == 1 {
        Lang::PtBr
    } else {
        Lang::En
    }
}

/// Looks `key` up in the current language, falling back to English, then to the key.
pub fn t(key: &str) -> &str {
    let table = if lang() == Lang::PtBr { PT_BR } else { EN };
    // shortcut: linear scan, a few dozen keys; switch to a sorted table + binary search past ~500.
    find(table, key).or_else(|| find(EN, key)).unwrap_or(key)
}

fn find<'a>(table: &'a [(&str, &str)], key: &str) -> Option<&'a str> {
    table.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
}

const EN: &[(&str, &str)] = &[
    ("menu.file", "File"),
    ("menu.edit", "Edit"),
    ("menu.view", "View"),
    ("menu.build", "Build"),
    ("menu.debug", "Debug"),
    ("menu.tools", "Tools"),
    ("menu.help", "Help"),
    ("toolbar.menu", "Menu"),
    ("toolbar.build", "Build"),
    ("toolbar.run", "Run"),
    ("toolbar.debug", "Debug"),
    ("toolbar.stop", "Stop"),
    ("toolbar.theme", "Theme"),
    ("tab.files", "Files"),
    ("tab.git", "Git"),
    ("tab.errors", "Errors"),
    ("tab.output", "Output"),
    ("solution.loading", "Loading solution..."),
    (
        "solution.dotnet_missing",
        "No .NET SDK found. Install one from https://dotnet.microsoft.com/download",
    ),
    ("solution.failed", "Could not open the solution:"),
    ("settings.title", "Settings"),
    ("settings.theme", "Theme"),
    ("settings.theme.dark", "Dark"),
    ("settings.theme.light", "Light"),
    ("settings.language", "Language"),
    ("settings.menu", "Menu bar"),
    ("settings.animations", "Animations"),
    ("settings.low_resource", "Low-resource mode"),
    ("settings.ligatures", "Font ligatures in the editor"),
    ("settings.editor_font", "Editor font"),
    ("settings.ui_font", "Interface font"),
    ("settings.ls.csharp", "C# language server"),
    ("settings.ls.fsharp", "F# language server"),
    ("settings.prefer_igpu", "Prefer the integrated GPU"),
    ("settings.restart", "Takes effect after restarting."),
    ("settings.on", "On"),
    ("settings.off", "Off"),
    (
        "settings.later",
        "Saved; takes effect in a later milestone.",
    ),
    ("settings.enter_to_apply", "Press Enter to apply."),
    ("settings.failed", "Could not save the settings file:"),
    (
        "settings.ignored",
        "The settings file was not used, defaults apply:",
    ),
    ("cmd.open_solution", "Open solution..."),
    ("cmd.save", "Save"),
    ("cmd.save_all", "Save all"),
    ("cmd.close_tab", "Close tab"),
    ("cmd.quit", "Quit"),
    ("cmd.undo", "Undo"),
    ("cmd.redo", "Redo"),
    ("cmd.cut", "Cut"),
    ("cmd.copy", "Copy"),
    ("cmd.paste", "Paste"),
    ("cmd.select_all", "Select all"),
    ("cmd.toggle_menu", "Show or hide the menu bar"),
    ("cmd.toggle_theme", "Switch light/dark theme"),
    ("cmd.settings", "Settings"),
    ("cmd.about", "About"),
    ("status.not_yet", "Not available yet."),
    ("status.no_sdk", "No .NET SDK found"),
    ("problems.none", "No problems."),
    (
        "open.picker_failed",
        "The file picker could not open (is a file-chooser portal running?). Start with: cadenza <file.sln|file.slnx>. Details:",
    ),
    ("editor.empty", "Open a file from the explorer."),
    ("tab.confirm", "Save changes to"),
    ("tab.save", "Save"),
    ("quit.confirm", "Some files have unsaved changes."),
    ("quit.save", "Save all and quit"),
    ("quit.discard", "Quit without saving"),
    ("tab.discard", "Don't save"),
    ("tab.cancel", "Cancel"),
    ("save.failed", "Could not save:"),
    ("open.failed", "Could not open the file:"),
    ("open.not_file", "Not a regular file:"),
    (
        "open.too_big",
        "File is too large to edit yet (limit 10 MB):",
    ),
    (
        "tree.empty",
        "No solution open. Start with: cadenza <file.sln|file.slnx>",
    ),
    ("status.ready", "Ready"),
    ("status.errors", "Errors"),
    ("status.warnings", "Warnings"),
    ("gpu.none.title", "No usable graphics adapter found"),
    (
        "gpu.none.body",
        "Cadenza draws on the GPU and needs a working Vulkan driver. Run `vulkaninfo --summary` to see what your system offers.",
    ),
    (
        "gpu.none.software",
        "Run with --software-render to use the CPU renderer. It works, but it will be slow.",
    ),
    (
        "gpu.software.warning",
        "Software renderer: expect slow drawing.",
    ),
    ("gpu.nodisplay.title", "Cadenza could not open a window"),
    (
        "gpu.nodisplay.body",
        "No display was found, or the Wayland/X11 libraries could not be loaded. Run it from a graphical session.",
    ),
];

const PT_BR: &[(&str, &str)] = &[
    ("menu.file", "Arquivo"),
    ("menu.edit", "Editar"),
    ("menu.view", "Exibir"),
    ("menu.build", "Compilar"),
    ("menu.debug", "Depurar"),
    ("menu.tools", "Ferramentas"),
    ("menu.help", "Ajuda"),
    ("toolbar.menu", "Menu"),
    ("toolbar.build", "Compilar"),
    ("toolbar.run", "Executar"),
    ("toolbar.debug", "Depurar"),
    ("toolbar.stop", "Parar"),
    ("toolbar.theme", "Tema"),
    ("tab.files", "Arquivos"),
    ("tab.git", "Git"),
    ("tab.errors", "Erros"),
    ("tab.output", "Saída"),
    ("solution.loading", "Carregando solução..."),
    (
        "solution.dotnet_missing",
        "SDK do .NET não encontrado. Instale em https://dotnet.microsoft.com/download",
    ),
    ("solution.failed", "Não foi possível abrir a solução:"),
    ("settings.title", "Configurações"),
    ("settings.theme", "Tema"),
    ("settings.theme.dark", "Escuro"),
    ("settings.theme.light", "Claro"),
    ("settings.language", "Idioma"),
    ("settings.menu", "Barra de menus"),
    ("settings.animations", "Animações"),
    ("settings.low_resource", "Modo de poucos recursos"),
    ("settings.ligatures", "Ligaduras de fonte no editor"),
    ("settings.editor_font", "Fonte do editor"),
    ("settings.ui_font", "Fonte da interface"),
    ("settings.ls.csharp", "Servidor de linguagem C#"),
    ("settings.ls.fsharp", "Servidor de linguagem F#"),
    ("settings.prefer_igpu", "Preferir a GPU integrada"),
    ("settings.restart", "Vale após reiniciar."),
    ("settings.on", "Ligado"),
    ("settings.off", "Desligado"),
    ("settings.later", "Salvo; passa a valer em um marco futuro."),
    ("settings.enter_to_apply", "Pressione Enter para aplicar."),
    (
        "settings.failed",
        "Não foi possível salvar o arquivo de configurações:",
    ),
    (
        "settings.ignored",
        "O arquivo de configurações não foi usado, valem os padrões:",
    ),
    ("cmd.open_solution", "Abrir solução..."),
    ("cmd.save", "Salvar"),
    ("cmd.save_all", "Salvar tudo"),
    ("cmd.close_tab", "Fechar aba"),
    ("cmd.quit", "Sair"),
    ("cmd.undo", "Desfazer"),
    ("cmd.redo", "Refazer"),
    ("cmd.cut", "Recortar"),
    ("cmd.copy", "Copiar"),
    ("cmd.paste", "Colar"),
    ("cmd.select_all", "Selecionar tudo"),
    ("cmd.toggle_menu", "Mostrar ou ocultar a barra de menus"),
    ("cmd.toggle_theme", "Alternar tema claro/escuro"),
    ("cmd.settings", "Configurações"),
    ("cmd.about", "Sobre"),
    ("status.not_yet", "Ainda não disponível."),
    ("status.no_sdk", "SDK do .NET não encontrado"),
    ("problems.none", "Nenhum problema."),
    (
        "open.picker_failed",
        "O seletor de arquivos não abriu (há um portal de seleção de arquivos em execução?). Inicie com: cadenza <arquivo.sln|arquivo.slnx>. Detalhes:",
    ),
    ("editor.empty", "Abra um arquivo pelo explorador."),
    ("tab.confirm", "Salvar alterações em"),
    ("tab.save", "Salvar"),
    ("quit.confirm", "Alguns arquivos têm alterações não salvas."),
    ("quit.save", "Salvar tudo e sair"),
    ("quit.discard", "Sair sem salvar"),
    ("tab.discard", "Não salvar"),
    ("tab.cancel", "Cancelar"),
    ("save.failed", "Não foi possível salvar:"),
    ("open.failed", "Não foi possível abrir o arquivo:"),
    ("open.not_file", "Não é um arquivo comum:"),
    (
        "open.too_big",
        "Arquivo grande demais para editar por enquanto (limite 10 MB):",
    ),
    (
        "tree.empty",
        "Nenhuma solução aberta. Inicie com: cadenza <arquivo.sln|arquivo.slnx>",
    ),
    ("status.ready", "Pronto"),
    ("status.errors", "Erros"),
    ("status.warnings", "Avisos"),
    (
        "gpu.none.title",
        "Nenhum adaptador gráfico utilizável foi encontrado",
    ),
    (
        "gpu.none.body",
        "O Cadenza desenha na GPU e precisa de um driver Vulkan funcionando. Execute `vulkaninfo --summary` para ver o que o seu sistema oferece.",
    ),
    (
        "gpu.none.software",
        "Execute com --software-render para usar o renderizador por CPU. Funciona, mas será lento.",
    ),
    (
        "gpu.software.warning",
        "Renderizador por software: o desenho será lento.",
    ),
    (
        "gpu.nodisplay.title",
        "O Cadenza não conseguiu abrir uma janela",
    ),
    (
        "gpu.nodisplay.body",
        "Nenhum display foi encontrado, ou as bibliotecas Wayland/X11 não puderam ser carregadas. Execute-o em uma sessão gráfica.",
    ),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_tables_have_the_same_keys_and_no_empty_text() {
        fn keys<'a>(t: &[(&'a str, &str)]) -> Vec<&'a str> {
            t.iter().map(|(k, _)| *k).collect()
        }
        assert_eq!(keys(EN), keys(PT_BR));
        assert!(EN.iter().chain(PT_BR).all(|(_, v)| !v.is_empty()));
    }

    #[test]
    fn unknown_key_is_shown_as_is() {
        assert_eq!(t("no.such.key"), "no.such.key");
    }
}

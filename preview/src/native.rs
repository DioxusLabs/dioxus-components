use blitz_traits::shell::ShellProvider;
use dioxus::prelude::*;
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Clone, Copy)]
pub(crate) struct NativeTheme(Signal<bool>);

#[component]
pub fn NativeApp() -> Element {
    let dark = use_context_provider(|| {
        NativeTheme(Signal::new(
            config_path()
                .as_deref()
                .and_then(read_theme)
                .unwrap_or_default(),
        ))
    });
    let theme = theme_name((dark.0)());

    rsx! {
        div { class: "dx-native-preview", "data-theme": theme, super::App {} }
    }
}

impl NativeTheme {
    pub(crate) fn set(mut self, dark: bool) {
        if *self.0.peek() == dark {
            return;
        }
        self.0.set(dark);
        if let Some(path) = config_path() {
            if let Err(error) = write_theme(&path, dark) {
                tracing::warn!(%error, "could not save preview theme");
            }
        }
    }
}

pub(crate) fn copy(text: &str) -> bool {
    let copied = try_consume_context::<Arc<dyn ShellProvider>>()
        .is_some_and(|shell| shell.set_clipboard_text(text.to_owned()).is_ok());
    if !copied {
        tracing::warn!("could not copy preview text");
    }
    copied
}

fn config_path() -> Option<PathBuf> {
    Some(dirs::config_dir()?.join("dioxus-components").join("theme"))
}

fn read_theme(path: &Path) -> Option<bool> {
    match std::fs::read_to_string(path).ok()?.trim() {
        "dark" => Some(true),
        "light" => Some(false),
        _ => None,
    }
}

fn write_theme(path: &Path, dark: bool) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, theme_name(dark))
}

fn theme_name(dark: bool) -> &'static str {
    if dark {
        "dark"
    } else {
        "light"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use blitz_traits::shell::ClipboardError;
    use std::sync::Mutex;

    #[derive(Default)]
    struct TestShell(Mutex<String>);

    impl ShellProvider for TestShell {
        fn set_clipboard_text(&self, text: String) -> Result<(), ClipboardError> {
            *self.0.lock().unwrap() = text;
            Ok(())
        }
    }

    #[test]
    fn copy_uses_the_native_shell_provider() {
        let vdom = VirtualDom::new(|| VNode::empty());
        let shell = Arc::new(TestShell::default());
        vdom.in_scope(ScopeId::ROOT, || {
            provide_context::<Arc<dyn ShellProvider>>(shell.clone());
            assert!(copy("preview text"));
        });
        assert_eq!(*shell.0.lock().unwrap(), "preview text");
    }

    #[test]
    fn theme_preference_round_trips() -> std::io::Result<()> {
        let base = std::env::temp_dir().join(format!("dioxus-preview-{}", fastrand::u64(..)));
        let path = base.join("settings").join("theme");
        assert_eq!(read_theme(&path), None);
        write_theme(&path, true)?;
        assert_eq!(read_theme(&path), Some(true));
        write_theme(&path, false)?;
        assert_eq!(read_theme(&path), Some(false));
        std::fs::write(&path, "invalid")?;
        assert_eq!(read_theme(&path), None);
        std::fs::remove_dir_all(base)
    }
}

use blitz_traits::shell::ShellProvider;
use dioxus::native::{set_color_scheme, use_color_scheme, ColorScheme};
use dioxus::prelude::*;
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Clone, Copy)]
pub(crate) struct NativeTheme(Signal<ThemePreference>);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum ThemePreference {
    #[default]
    System,
    Light,
    Dark,
}

impl ThemePreference {
    fn scheme(self) -> Option<ColorScheme> {
        match self {
            Self::System => None,
            Self::Light => Some(ColorScheme::Light),
            Self::Dark => Some(ColorScheme::Dark),
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::System => "System",
            Self::Light => "Light",
            Self::Dark => "Dark",
        }
    }
}

#[component]
pub fn NativeApp() -> Element {
    use_context_provider(|| {
        let preference = config_path()
            .as_deref()
            .and_then(read_theme)
            .unwrap_or_default();
        set_color_scheme(preference.scheme());
        NativeTheme(Signal::new(preference))
    });

    rsx! { super::App {} }
}

impl NativeTheme {
    pub(crate) fn set_dark_mode(self, dark: bool) {
        self.set(if dark {
            ThemePreference::Dark
        } else {
            ThemePreference::Light
        });
    }

    fn set(mut self, preference: ThemePreference) {
        if *self.0.peek() == preference {
            return;
        }
        set_color_scheme(preference.scheme());
        self.0.set(preference);
        if let Some(path) = config_path() {
            if let Err(error) = write_theme(&path, preference) {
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

#[component]
pub(crate) fn NativeThemeSwitch() -> Element {
    let theme = use_context::<NativeTheme>();
    let title = match use_color_scheme()() {
        ColorScheme::Light => "Current color scheme: Light",
        ColorScheme::Dark => "Current color scheme: Dark",
    };
    rsx! {
        div { class: "dx-native-theme-switch", role: "group", aria_label: "Color scheme", title,
            for choice in [ThemePreference::Light, ThemePreference::Dark, ThemePreference::System] {
                button {
                    r#type: "button",
                    aria_pressed: (theme.0)() == choice,
                    onclick: move |_| theme.set(choice),
                    {choice.label()}
                }
            }
        }
    }
}

fn config_path() -> Option<PathBuf> {
    Some(dirs::config_dir()?.join("dioxus-components").join("theme"))
}

fn read_theme(path: &Path) -> Option<ThemePreference> {
    match std::fs::read_to_string(path).ok()?.trim() {
        "system" => Some(ThemePreference::System),
        "light" => Some(ThemePreference::Light),
        "dark" => Some(ThemePreference::Dark),
        _ => None,
    }
}

fn write_theme(path: &Path, preference: ThemePreference) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, preference.label().to_ascii_lowercase())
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
        for preference in [
            ThemePreference::Dark,
            ThemePreference::Light,
            ThemePreference::System,
        ] {
            write_theme(&path, preference)?;
            assert_eq!(read_theme(&path), Some(preference));
        }
        assert_eq!(ThemePreference::default(), ThemePreference::System);
        assert_eq!(ThemePreference::default().scheme(), None);
        std::fs::write(&path, "invalid")?;
        assert_eq!(read_theme(&path), None);
        std::fs::remove_dir_all(base)
    }
}

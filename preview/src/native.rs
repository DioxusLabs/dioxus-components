use dioxus::native::{set_color_scheme, use_color_scheme, ColorScheme};
use dioxus::prelude::*;
use std::path::{Path, PathBuf};

mod block_preview;
pub(crate) use block_preview::BlockPreview;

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

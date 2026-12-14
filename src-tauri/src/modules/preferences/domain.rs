//! Typed preferences (`docs/domain.md` §0): theme, Igui accent, font and Zen mode.

use serde::Serialize;

use crate::shared::error::AppError;

/// Which theme to show. `System` follows the OS: Helios when light, Selene
/// when dark (decision Q8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemeChoice {
    #[default]
    System,
    Helios,
    Selene,
    Eos,
    /// Dark forest green with a brutalist look (square, heavy, hard shadows).
    Igui,
    /// The Gruvbox dark colours on a black background, with a yellow accent.
    Gruvbox,
    /// A calm apocalypse: forest greens, fog and moss with a lichen accent.
    Kryeohs,
}

impl ThemeChoice {
    pub fn parse(text: &str) -> Result<Self, AppError> {
        match text {
            "system" => Ok(Self::System),
            "helios" => Ok(Self::Helios),
            "selene" => Ok(Self::Selene),
            "eos" => Ok(Self::Eos),
            "igui" => Ok(Self::Igui),
            "gruvbox" => Ok(Self::Gruvbox),
            "kryeohs" => Ok(Self::Kryeohs),
            _ => Err(AppError::validation(
                "preferences.invalid_theme",
                "Choose Helios, Selene, Eos, Igui, Gruvbox, Kryeohs, or follow the system.",
            )),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Helios => "helios",
            Self::Selene => "selene",
            Self::Eos => "eos",
            Self::Igui => "igui",
            Self::Gruvbox => "gruvbox",
            Self::Kryeohs => "kryeohs",
        }
    }
}

/// The accent colour of the Igui theme. It is kept while another theme is
/// selected and has no effect there.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum AccentChoice {
    /// Lime green, Igui's original accent.
    #[default]
    Moss,
    Ember,
    Glacier,
    Orchid,
    Bone,
}

impl AccentChoice {
    pub const ALL: [Self; 5] = [
        Self::Moss,
        Self::Ember,
        Self::Glacier,
        Self::Orchid,
        Self::Bone,
    ];

    pub fn parse(text: &str) -> Result<Self, AppError> {
        Self::ALL
            .into_iter()
            .find(|choice| choice.as_str() == text)
            .ok_or_else(|| {
                AppError::validation(
                    "preferences.invalid_accent",
                    "Choose one of the listed accent colours.",
                )
            })
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Moss => "moss",
            Self::Ember => "ember",
            Self::Glacier => "glacier",
            Self::Orchid => "orchid",
            Self::Bone => "bone",
        }
    }
}

/// The app's typeface. `System` uses the OS font; the others are bundled with
/// the app so they look the same everywhere and work offline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum FontChoice {
    #[default]
    System,
    Inter,
    Atkinson,
    Nunito,
    Literata,
    Mono,
}

impl FontChoice {
    pub const ALL: [Self; 6] = [
        Self::System,
        Self::Inter,
        Self::Atkinson,
        Self::Nunito,
        Self::Literata,
        Self::Mono,
    ];

    pub fn parse(text: &str) -> Result<Self, AppError> {
        Self::ALL
            .into_iter()
            .find(|choice| choice.as_str() == text)
            .ok_or_else(|| {
                AppError::validation(
                    "preferences.invalid_font",
                    "Choose one of the listed fonts.",
                )
            })
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Inter => "inter",
            Self::Atkinson => "atkinson",
            Self::Nunito => "nunito",
            Self::Literata => "literata",
            Self::Mono => "mono",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Preferences {
    pub theme: ThemeChoice,
    pub accent: AccentChoice,
    pub font: FontChoice,
    pub zen_mode: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_every_choice_and_round_trips_text() {
        for choice in [
            ThemeChoice::System,
            ThemeChoice::Helios,
            ThemeChoice::Selene,
            ThemeChoice::Eos,
            ThemeChoice::Igui,
            ThemeChoice::Gruvbox,
            ThemeChoice::Kryeohs,
        ] {
            assert_eq!(ThemeChoice::parse(choice.as_str()).unwrap(), choice);
        }
    }

    #[test]
    fn invalid_theme_rejected() {
        for text in ["", "Helios", "Igui", "dark", "sol"] {
            let error = ThemeChoice::parse(text).unwrap_err();
            assert_eq!(error.code(), "preferences.invalid_theme", "input {text:?}");
        }
    }

    #[test]
    fn parses_every_accent_and_round_trips_text() {
        for accent in AccentChoice::ALL {
            assert_eq!(AccentChoice::parse(accent.as_str()).unwrap(), accent);
            assert_eq!(
                serde_json::to_value(accent).unwrap(),
                serde_json::json!(accent.as_str())
            );
        }
    }

    #[test]
    fn invalid_accent_rejected() {
        for text in ["", "Moss", "lime", "#b4e35b"] {
            let error = AccentChoice::parse(text).unwrap_err();
            assert_eq!(error.code(), "preferences.invalid_accent", "input {text:?}");
        }
    }

    #[test]
    fn parses_every_font_and_round_trips_text() {
        for font in FontChoice::ALL {
            assert_eq!(FontChoice::parse(font.as_str()).unwrap(), font);
            assert_eq!(
                serde_json::to_value(font).unwrap(),
                serde_json::json!(font.as_str())
            );
        }
    }

    #[test]
    fn invalid_font_rejected() {
        for text in ["", "Inter", "comic-sans", "jetbrains"] {
            let error = FontChoice::parse(text).unwrap_err();
            assert_eq!(error.code(), "preferences.invalid_font", "input {text:?}");
        }
    }

    #[test]
    fn defaults_follow_system_without_zen() {
        assert_eq!(
            Preferences::default(),
            Preferences {
                theme: ThemeChoice::System,
                accent: AccentChoice::Moss,
                font: FontChoice::System,
                zen_mode: false
            }
        );
        assert_eq!(
            serde_json::to_value(Preferences::default()).unwrap(),
            serde_json::json!({
                "theme": "system",
                "accent": "moss",
                "font": "system",
                "zenMode": false
            })
        );
    }
}

//! Typed preferences (`docs/domain.md` §0): theme and Zen mode.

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
}

impl ThemeChoice {
    pub fn parse(text: &str) -> Result<Self, AppError> {
        match text {
            "system" => Ok(Self::System),
            "helios" => Ok(Self::Helios),
            "selene" => Ok(Self::Selene),
            "eos" => Ok(Self::Eos),
            _ => Err(AppError::validation(
                "preferences.invalid_theme",
                "Choose Helios, Selene, Eos, or follow the system.",
            )),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Helios => "helios",
            Self::Selene => "selene",
            Self::Eos => "eos",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Preferences {
    pub theme: ThemeChoice,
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
        ] {
            assert_eq!(ThemeChoice::parse(choice.as_str()).unwrap(), choice);
        }
    }

    #[test]
    fn invalid_theme_rejected() {
        for text in ["", "Helios", "dark", "sol"] {
            let error = ThemeChoice::parse(text).unwrap_err();
            assert_eq!(error.code(), "preferences.invalid_theme", "input {text:?}");
        }
    }

    #[test]
    fn defaults_follow_system_without_zen() {
        assert_eq!(
            Preferences::default(),
            Preferences {
                theme: ThemeChoice::System,
                zen_mode: false
            }
        );
        assert_eq!(
            serde_json::to_value(Preferences::default()).unwrap(),
            serde_json::json!({ "theme": "system", "zenMode": false })
        );
    }
}

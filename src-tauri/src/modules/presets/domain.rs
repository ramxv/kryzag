use serde::{Deserialize, Serialize};

use crate::shared::error::AppError;

/// Where a configuration came from: shipped by Kryzag or created by the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ConfigSource {
    Suggested,
    User,
}

/// A reusable time-block configuration (preset): a name plus a focus/break
/// duration pair. It can only be built through [`TimeBlockConfig::new`], so
/// every instance satisfies the domain invariants.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeBlockConfig {
    name: String,
    focus_seconds: u32,
    break_seconds: u32,
    source: ConfigSource,
}

impl TimeBlockConfig {
    /// Validates and builds a configuration.
    ///
    /// Rules (`docs/domain.md` §1): the trimmed name must not be empty, both
    /// durations must be non-zero, and focus must be strictly longer than break.
    pub fn new(
        name: &str,
        focus_seconds: u32,
        break_seconds: u32,
        source: ConfigSource,
    ) -> Result<Self, AppError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(AppError::validation(
                "config.blank_name",
                "The time block needs a name.",
            ));
        }
        if focus_seconds == 0 {
            return Err(AppError::validation(
                "config.zero_focus",
                "The focus block must be longer than zero.",
            ));
        }
        if break_seconds == 0 {
            return Err(AppError::validation(
                "config.zero_break",
                "The break block must be longer than zero.",
            ));
        }
        if focus_seconds <= break_seconds {
            return Err(AppError::validation(
                "config.focus_not_greater_than_break",
                "The focus block must be longer than the break block.",
            ));
        }

        Ok(Self {
            name: name.to_owned(),
            focus_seconds,
            break_seconds,
            source,
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn focus_seconds(&self) -> u32 {
        self.focus_seconds
    }

    pub fn break_seconds(&self) -> u32 {
        self.break_seconds
    }

    pub fn source(&self) -> ConfigSource {
        self.source
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn validation_code(result: Result<TimeBlockConfig, AppError>) -> &'static str {
        match result {
            Err(AppError::Validation { code, .. }) => code,
            other => panic!("expected a validation error, got {other:?}"),
        }
    }

    #[test]
    fn accepts_focus_greater_than_break() {
        let config = TimeBlockConfig::new("Math Study", 3000, 600, ConfigSource::User).unwrap();

        assert_eq!(config.name(), "Math Study");
        assert_eq!(config.focus_seconds(), 3000);
        assert_eq!(config.break_seconds(), 600);
        assert_eq!(config.source(), ConfigSource::User);
    }

    #[test]
    fn accepts_smallest_valid_pair() {
        let config = TimeBlockConfig::new("Sprint", 2, 1, ConfigSource::Suggested).unwrap();

        assert_eq!((config.focus_seconds(), config.break_seconds()), (2, 1));
    }

    #[test]
    fn rejects_focus_equal_to_break() {
        let result = TimeBlockConfig::new("Even", 600, 600, ConfigSource::User);

        assert_eq!(
            validation_code(result),
            "config.focus_not_greater_than_break"
        );
    }

    #[test]
    fn rejects_focus_less_than_break() {
        let result = TimeBlockConfig::new("Backwards", 300, 600, ConfigSource::User);

        assert_eq!(
            validation_code(result),
            "config.focus_not_greater_than_break"
        );
    }

    #[test]
    fn rejects_zero_focus() {
        let result = TimeBlockConfig::new("No focus", 0, 600, ConfigSource::User);

        assert_eq!(validation_code(result), "config.zero_focus");
    }

    #[test]
    fn rejects_zero_break() {
        let result = TimeBlockConfig::new("No break", 3000, 0, ConfigSource::User);

        assert_eq!(validation_code(result), "config.zero_break");
    }

    #[test]
    fn rejects_blank_name() {
        for name in ["", "   ", "\t\n"] {
            let result = TimeBlockConfig::new(name, 3000, 600, ConfigSource::User);

            assert_eq!(
                validation_code(result),
                "config.blank_name",
                "name {name:?}"
            );
        }
    }

    #[test]
    fn trims_name_whitespace() {
        let config =
            TimeBlockConfig::new("  Work Session \n", 3000, 600, ConfigSource::User).unwrap();

        assert_eq!(config.name(), "Work Session");
    }

    #[test]
    fn invalid_cases_have_distinct_codes() {
        let codes = [
            validation_code(TimeBlockConfig::new(" ", 3000, 600, ConfigSource::User)),
            validation_code(TimeBlockConfig::new("A", 0, 600, ConfigSource::User)),
            validation_code(TimeBlockConfig::new("A", 3000, 0, ConfigSource::User)),
            validation_code(TimeBlockConfig::new("A", 600, 600, ConfigSource::User)),
        ];

        let mut unique = codes.to_vec();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), codes.len(), "codes: {codes:?}");
    }

    #[test]
    fn config_source_serializes_lowercase() {
        assert_eq!(
            serde_json::to_string(&ConfigSource::Suggested).unwrap(),
            "\"suggested\""
        );
        assert_eq!(
            serde_json::to_string(&ConfigSource::User).unwrap(),
            "\"user\""
        );
        assert_eq!(
            serde_json::from_str::<ConfigSource>("\"suggested\"").unwrap(),
            ConfigSource::Suggested
        );
        assert_eq!(
            serde_json::from_str::<ConfigSource>("\"user\"").unwrap(),
            ConfigSource::User
        );
    }

    #[test]
    fn config_source_rejects_unknown_value() {
        for raw in ["\"custom\"", "\"User\"", "\"SUGGESTED\"", "\"\""] {
            assert!(
                serde_json::from_str::<ConfigSource>(raw).is_err(),
                "{raw} should be rejected"
            );
        }
    }
}

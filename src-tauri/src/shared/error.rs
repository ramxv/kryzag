use serde::ser::{Serialize, SerializeStruct, Serializer};

/// Application error exposed to the frontend as `{ "code": ..., "message": ... }`.
///
/// Internal failure details are logged when the error is created and are never
/// serialized, so the frontend only receives a generic message.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum AppError {
    /// User input or a domain invariant was rejected. `code` identifies the rule.
    #[error("{message}")]
    Validation { code: &'static str, message: String },
    /// A requested record does not exist. `code` identifies what was missing.
    #[error("{message}")]
    NotFound { code: &'static str, message: String },
    /// An unexpected failure whose details stay in the log.
    #[error("An unexpected error occurred.")]
    Internal,
}

impl AppError {
    pub fn validation(code: &'static str, message: impl Into<String>) -> Self {
        Self::Validation {
            code,
            message: message.into(),
        }
    }

    pub fn not_found(code: &'static str, message: impl Into<String>) -> Self {
        Self::NotFound {
            code,
            message: message.into(),
        }
    }

    /// Logs `source` and returns an error that does not carry it.
    pub fn internal(source: impl std::fmt::Display) -> Self {
        log::error!("internal error: {source}");
        Self::Internal
    }

    pub fn code(&self) -> &'static str {
        match self {
            Self::Validation { code, .. } | Self::NotFound { code, .. } => code,
            Self::Internal => "internal",
        }
    }
}

impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut state = serializer.serialize_struct("AppError", 2)?;
        state.serialize_field("code", self.code())?;
        state.serialize_field("message", &self.to_string())?;
        state.end()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    #[test]
    fn validation_error_serializes_code_and_message() {
        let error = AppError::validation("config.blank_name", "Name is required.");

        let value = serde_json::to_value(&error).unwrap();

        assert_eq!(
            value,
            json!({ "code": "config.blank_name", "message": "Name is required." })
        );
    }

    #[test]
    fn not_found_error_serializes_code_and_message() {
        let error = AppError::not_found("preset.not_found", "That preset no longer exists.");

        assert_eq!(
            serde_json::to_value(&error).unwrap(),
            json!({ "code": "preset.not_found", "message": "That preset no longer exists." })
        );
    }

    #[test]
    fn internal_error_hides_source_details() {
        let error = AppError::internal("disk I/O failed at /home/user/.local/kryzag.db");

        let value = serde_json::to_value(&error).unwrap();

        assert_eq!(
            value,
            json!({ "code": "internal", "message": "An unexpected error occurred." })
        );
        let serialized = value.to_string();
        assert!(!serialized.contains("disk I/O"));
        assert!(!serialized.contains("kryzag.db"));
    }

    #[test]
    fn error_json_has_only_code_and_message_keys() {
        let errors = [
            AppError::validation("config.zero_focus", "Focus must be longer than zero."),
            AppError::not_found("preset.not_found", "That preset no longer exists."),
            AppError::internal("boom"),
        ];

        for error in errors {
            let value = serde_json::to_value(&error).unwrap();
            let Value::Object(map) = value else {
                panic!("expected a JSON object for {error:?}");
            };
            let mut keys: Vec<&str> = map.keys().map(String::as_str).collect();
            keys.sort_unstable();
            assert_eq!(keys, ["code", "message"]);
        }
    }
}

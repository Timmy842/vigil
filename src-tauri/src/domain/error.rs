use thiserror::Error;

#[derive(Debug, Error)]
pub enum VigilError {
    #[error("Windows API error: {0}")]
    WindowsApi(String),
    #[error("Database error: {0}")]
    Database(String),
    #[error("Rule not found: {0}")]
    RuleNotFound(u32),
    #[error("Process not found: {0}")]
    ProcessNotFound(String),
}

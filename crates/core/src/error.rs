use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("invalid amount: {0}")]
    InvalidAmount(String),

    #[error("missing required field: {field}")]
    MissingField { field: &'static str },
}
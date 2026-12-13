use std::fmt::format;
use axum::{http::StatusCode, response::{IntoResponse, Response}, Json };
use serde_json::json;

#[derive(Debug)]
pub enum AppError {
    BadRequest(String),
    Unauthorized,
    Forbidden,
    NotFound(&'static str),
    Conflict(String),
    Internal(String)
}

pub type AppResult<T> = Result<T, AppError>;

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let(status, message) = match self {
            AppError::BadRequest(message) => (StatusCode::BAD_REQUEST, message),
            AppError::Conflict(message) => (StatusCode::CONFLICT, message),
            AppError::NotFound(message) => (StatusCode::NOT_FOUND, format!("{message} not found")),
            AppError::Forbidden => (StatusCode::FORBIDDEN, "You are not allowed to do that".to_string()),
            AppError::Unauthorized => (StatusCode::UNAUTHORIZED, "Please sign in".to_string()),
            AppError::Internal(message) => {
                tracing::error!("internal error: {message}");
                (StatusCode::INTERNAL_SERVER_ERROR, message)
            }
        };

        (status, Json(json!({ "error": message }))).into_response()
    }
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        match &err {
            sqlx::Error::RowNotFound => AppError::NotFound("not found"),
            sqlx::Error::Database(db) => {
                if db.is_unique_violation() {
                    AppError::Conflict("Record already exists".to_string())
                } else if db.is_check_violation() {
                    AppError::BadRequest("Invalid data".to_string())
                } else {
                    AppError::Internal(err.to_string())
                }
            }
            _ => AppError::Internal(err.to_string())
        }
    }
}

pub fn one_of(values: &str, allowed: &[&str], field: &str) -> AppResult<()> {
    if allowed.contains(&values) {
        Ok(())
    } else {
        Err(AppError::BadRequest(format!("{field} must be one of: {}", allowed.join(", "))))
    }
}

pub fn require(value: &str, field: &str) -> AppResult<()> {
    if value.trim().is_empty() {
        return Err(AppError::BadRequest(format!("{field} is required")))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    //blank text should be rejected
    fn black_text_rejected() {
        assert!(require(" ", "Name").is_err());
        assert!(require("Hamza", "Name").is_ok());
    }

    #[test]
    // only listed values should pass
    fn only_listed_values_pass() {
        assert!(one_of("Sarah", &["Sarah", "John"], "Name").is_ok());
        assert!(one_of("Hamza", &["Sarah", "John"], "Name").is_err());
    }
}
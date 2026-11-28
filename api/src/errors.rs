use axum::{
    http::StatusCode,
    response::{ Response, IntoResponse },
    Json,
};
use serde::Serialize;

#[derive(Serialize)]
pub enum AppError{
    NotFound(String),
    BadRequest(String),
    Conflict(String),
    Unauthorized,
    Forbidden,
    DatabaseError(String),
    InternalError,
}
#[derive(Serialize)]
struct ErrorResponse {
    message: String,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::NotFound(message) =>
                (StatusCode::NOT_FOUND, message),

            Self::BadRequest(message) =>
                (StatusCode::BAD_REQUEST, message),

            Self::Conflict(message) =>
                (StatusCode::CONFLICT, message),

            Self::Unauthorized =>
                (StatusCode::UNAUTHORIZED, "Unauthorized".into()),

            Self::Forbidden =>
                (StatusCode::FORBIDDEN, "Forbidden".into()),

            Self::DatabaseError(error) => {
                eprintln!("Database error: {error}");

                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Database operation failed".into(),
                )
            }

            Self::InternalError =>
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Internal server error".into(),
                ),
        };

        (status, Json(ErrorResponse { message })).into_response()
    }
}

impl From<sqlx::Error> for AppError {
    fn from(error: sqlx::Error) -> Self {
        Self::DatabaseError(error.to_string())
    }
}
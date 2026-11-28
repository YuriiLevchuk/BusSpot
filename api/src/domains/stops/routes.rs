use axum::{
    extract::State,
    http::StatusCode,
    routing::get,
    Json, Router,
};
use sqlx::PgPool;
use super::{dto::StopDto, repository};

async fn get_stops(
    State(pool): State<PgPool>,
) -> Result<Json<Vec<StopDto>>, StatusCode> {
    let stops = repository::find_all(&pool)
        .await
        .map_err(|error| {
            eprintln!("Failed to load stops: {error}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    let response = stops
        .into_iter()
        .map(StopDto::from)
        .collect();

    Ok(Json(response))
}

pub fn router() -> Router<PgPool> {
    Router::new()
        .route("/", get(get_stops))
}
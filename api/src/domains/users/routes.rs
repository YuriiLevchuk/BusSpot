use crate::domains;
use crate::errors::AppError;
use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::get,
};
use domains::shared::validation::{validate_latitude, validate_longitude, validate_not_empty};
use sqlx::PgPool;

async fn get_stops(State(pool): State<PgPool>) -> Result<Json<Vec<StopDto>>, AppError> {
}

async fn get_stop_by_id(
) -> Result<Json<StopDto>, AppError> {
}

async fn create_stop(
) -> Result<(StatusCode, Json<StopDto>), AppError> {
}

async fn edit_stop(
) -> Result<Json<StopDto>, AppError> {
    if let Some(name) = &dto.name {
        validate_not_empty(name, "Stop name")?;
    }
    if let Some(latitude) = dto.latitude {
        validate_latitude(latitude)?;
    }
    if let Some(longitude) = dto.longitude {
        validate_longitude(longitude)?;
    }

    let stop = repository::update(&pool, id, &dto)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Stop {id} not found")))?;

    Ok(Json(StopDto::from(stop)))
}

async fn delete_stop(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<StatusCode, AppError> {
    let deleted = repository::delete(&pool, id).await?;
    if !deleted {
        return Err(AppError::NotFound(format!("Stop {id} not found")));
    }
    Ok(StatusCode::NO_CONTENT)
}
pub fn router() -> Router<PgPool> {
    Router::new()
        .route("/", get(get_stops).post(create_stop))
        .route(
            "/{id}",
            get(get_stop_by_id).patch(edit_stop).delete(delete_stop),
        )
}

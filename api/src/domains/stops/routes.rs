use axum::{
    extract::{State, Path},
    routing::get,
    Json, Router,
};
use axum::routing::post;
use reqwest::StatusCode;
use sqlx::PgPool;
use crate::domains::stops::dto::{CreateStopDto, UpdateStopDto};
use crate::errors::AppError;
use super::{dto::StopDto, repository};

async fn get_stops(
    State(pool): State<PgPool>,
) -> Result<Json<Vec<StopDto>>, AppError> {
    let stops = repository::find_all(&pool).await?;

    let response = stops
        .into_iter()
        .map(StopDto::from)
        .collect();

    Ok(Json(response))
}

async fn get_stop_by_id(
    State(pool): State<PgPool>,
    Path(id): Path<i64>
) -> Result<Json<StopDto>, AppError> {
    let stop = repository::find_by_id(&pool, id).await?
        .ok_or_else(|| AppError::NotFound(
            format!("Stop {id} not found")
        ))?;
    let response = StopDto::from(stop);

    Ok(Json(response))
}

async fn create_stop(
    State(pool): State<PgPool>,
    Json(dto): Json<CreateStopDto>
) -> Result<(StatusCode, Json<StopDto>), AppError> {
    let stop = repository::create(&pool, dto).await?;

    Ok((
        StatusCode::CREATED,
        Json(StopDto::from(stop)),
    ))
}

async fn edit_stop(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    Json(dto): Json<UpdateStopDto>
) -> Result<Json<StopDto>, AppError> {
    let stop = repository::update(&pool, id, &dto)
        .await?
    .ok_or_else(|| AppError::NotFound(format!("Stop {id} not found")))?;

    Ok(Json(StopDto::from(stop)))
}

async fn delete_stop(
    State(pool): State<PgPool>,
    Path(id): Path<i64>
) -> Result<StatusCode, AppError> {
    let deleted = repository::delete(&pool, id).await?;
    if !deleted {
        return Err(AppError::NotFound(format!("Stop {id} not found")))
    }
    Ok(StatusCode::NO_CONTENT)
}
pub fn router() -> Router<PgPool> {
    Router::new()
        .route("/", get(get_stops))
        .route("/{id}", get(get_stop_by_id))
        .route("/create", post(create_stop))
        .route("/{id}", post(edit_stop))
        .route("/{id}", post(delete_stop))
}
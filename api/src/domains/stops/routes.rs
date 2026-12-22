use super::{dto::StopDto, repository};
use crate::domains;
use crate::domains::stops::dto::{CreateStopDto, UpdateStopDto};
use crate::errors::AppError;
use crate::state::AppState;
use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::get,
};
use domains::shared::validation::{validate_latitude, validate_longitude, validate_not_empty};

async fn get_stops(State(state): State<AppState>) -> Result<Json<Vec<StopDto>>, AppError> {
    let stops = repository::find_all(&state.pool).await?;

    let response = stops.into_iter().map(StopDto::from).collect();

    Ok(Json(response))
}

async fn get_stop_by_id(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<StopDto>, AppError> {
    let stop = repository::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Stop {id} not found")))?;
    let response = StopDto::from(stop);

    Ok(Json(response))
}

async fn create_stop(
    State(state): State<AppState>,
    Json(dto): Json<CreateStopDto>,
) -> Result<(StatusCode, Json<StopDto>), AppError> {
    validate_not_empty(&dto.name, "Stop name")?;
    validate_latitude(dto.latitude)?;
    validate_longitude(dto.longitude)?;

    let stop = repository::create(&state.pool, dto).await?;

    Ok((StatusCode::CREATED, Json(StopDto::from(stop))))
}

async fn edit_stop(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(dto): Json<UpdateStopDto>,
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

    let stop = repository::update(&state.pool, id, &dto)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Stop {id} not found")))?;

    Ok(Json(StopDto::from(stop)))
}

async fn delete_stop(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, AppError> {
    let deleted = repository::delete(&state.pool, id).await?;
    if !deleted {
        return Err(AppError::NotFound(format!("Stop {id} not found")));
    }
    Ok(StatusCode::NO_CONTENT)
}
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(get_stops).post(create_stop))
        .route(
            "/{id}",
            get(get_stop_by_id).patch(edit_stop).delete(delete_stop),
        )
}

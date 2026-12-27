use axum::{Extension, Json, Router, routing::get};
use reqwest::Client;

use super::{dto::VehiclePositionDto, zbiorkom};
use crate::{errors::AppError, state::AppState};

pub(crate) fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(get_positions))
        .layer(Extension(Client::new()))
}

async fn get_positions(
    Extension(client): Extension<Client>,
) -> Result<Json<Vec<VehiclePositionDto>>, AppError> {
    let feed = zbiorkom::fetch_positions(&client).await?;

    Ok(Json(
        feed.entity
            .into_iter()
            .filter_map(VehiclePositionDto::from_entity)
            .collect(),
    ))
}
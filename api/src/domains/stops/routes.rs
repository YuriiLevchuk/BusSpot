use axum::Json;
use axum::routing::{get, Router};
use super::dto::StopDto;

async fn get_stops() -> Json<Vec<StopDto>> {
    Json(vec![
        StopDto{
            id: 1,
            name: "Centrum".to_string(),
            latitude: 50.811,
            longitude: 50.811,
        }
    ])
}


pub fn router() -> Router {
    Router::new()
        .route("/", get(get_stops))
}
use crate::domains::stops::model::Stop;
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub struct StopDto {
    pub id: i64,
    pub name: String,
    pub latitude: f64,
    pub longitude: f64,
}

#[derive(Deserialize)]
pub struct CreateStopDto {
    pub name: String,
    pub latitude: f64,
    pub longitude: f64,
}

#[derive(Deserialize)]
pub struct UpdateStopDto {
    pub name: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
}

impl From<Stop> for StopDto {
    fn from(stop: Stop) -> Self {
        Self {
            id: stop.id,
            name: stop.name,
            latitude: stop.latitude,
            longitude: stop.longitude,
        }
    }
}

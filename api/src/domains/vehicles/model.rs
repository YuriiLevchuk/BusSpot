use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, sqlx::Type, Serialize, Deserialize)]
#[sqlx(type_name = "vehicle_type", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum VehicleType {
    Bus,
    Tram,
}

#[derive(sqlx::FromRow, Debug)]
pub struct Vehicle {
    pub id: i64,
    pub fleet_number: String,
    pub registration_number: Option<String>,
    pub model: String,
    pub vehicle_type: VehicleType,
    pub created_at: DateTime<Utc>,
}

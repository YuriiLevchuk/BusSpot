use chrono::{DateTime, Utc};
use serde::{Deserialize, Deserializer, Serialize};

use super::model::{Vehicle, VehicleType};

#[derive(Serialize)]
pub struct VehicleDto {
    pub id: i64,
    pub fleet_number: String,
    pub registration_number: Option<String>,
    pub model: String,
    pub vehicle_type: VehicleType,
    pub created_at: DateTime<Utc>,
}

#[derive(Deserialize)]
pub struct CreateVehicleDto {
    pub fleet_number: String,
    pub registration_number: Option<String>,
    pub model: String,
    pub vehicle_type: VehicleType,
}

#[derive(Deserialize)]
pub struct UpdateVehicleDto {
    pub fleet_number: Option<String>,
    #[serde(default, deserialize_with = "deserialize_registration_number")]
    pub registration_number: Option<Option<String>>,
    pub model: Option<String>,
    pub vehicle_type: Option<VehicleType>,
}

// Preserve the difference between an omitted PATCH field and an explicit JSON null.
fn deserialize_registration_number<'de, D>(
    deserializer: D,
) -> Result<Option<Option<String>>, D::Error>
where
    D: Deserializer<'de>,
{
    Option::<String>::deserialize(deserializer).map(Some)
}

impl From<Vehicle> for VehicleDto {
    fn from(vehicle: Vehicle) -> Self {
        Self {
            id: vehicle.id,
            fleet_number: vehicle.fleet_number,
            registration_number: vehicle.registration_number,
            model: vehicle.model,
            vehicle_type: vehicle.vehicle_type,
            created_at: vehicle.created_at,
        }
    }
}

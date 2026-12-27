use serde::{Serialize};
use crate::domains::vehicles::VehicleType;
use crate::domains::vehicles_monitoring::model::FeedEntity;

#[derive(Debug, Serialize)]
pub struct VehiclePositionDto {
    pub external_id: String,
    pub fleet_number: Option<String>,
    pub vehicle_type: Option<VehicleType>,
    pub license_plate: Option<String>,
    pub route_id: Option<String>,
    pub latitude: f32,
    pub longitude: f32,
    pub bearing: Option<f32>,
    pub speed: Option<f32>,
    pub timestamp: Option<u64>,
}

fn parse_vehicle_type(external_id: &str) -> Option<VehicleType> {
    match external_id.split_once(':')?.0 {
        "0" => Some(VehicleType::Tram),
        "3" => Some(VehicleType::Bus),
        _ => None,
    }
}
impl VehiclePositionDto {
    pub(super) fn from_entity(entity: FeedEntity) -> Option<Self> {
        let vehicle = entity.vehicle?;
        let position = vehicle.position?;
        let descriptor = vehicle.vehicle?;
        let external_id = descriptor.id?;
        let vehicle_type = parse_vehicle_type(&external_id);

        Some(Self {
            external_id,
            fleet_number: descriptor.label,
            vehicle_type,
            license_plate: descriptor.license_plate,
            route_id: vehicle.trip.and_then(|trip| trip.route_id),
            latitude: position.latitude,
            longitude: position.longitude,
            bearing: position.bearing,
            speed: position.speed,
            timestamp: vehicle.timestamp,
        })
    }
}
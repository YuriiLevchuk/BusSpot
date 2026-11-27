use prost::Message;
use std::time::Duration;

const VEHICLE_POSITIONS_URL: &str =
    "https://api.zbiorkom.live/api6-open/czestochowa/gtfsRealtime/default/vehiclePositions";
const TEST_VEHICLE_ENTITY_ID: &str = "vehiclePosition/default/3:083";

pub fn start() {
    tokio::spawn(poll_every_five_seconds());
}

async fn poll_every_five_seconds() {
    let client = reqwest::Client::new();
    let mut interval = tokio::time::interval(Duration::from_secs(5));

    loop {
        interval.tick().await;

        match client.get(VEHICLE_POSITIONS_URL).send().await {
            Ok(response) => {
                let status = response.status();

                if !status.is_success() {
                    eprintln!("Polling request failed with status {status}.");
                    continue;
                }

                match response.bytes().await {
                    Ok(body) => match FeedMessage::decode(body.as_ref()) {
                        Ok(feed) => log_vehicle_positions(&feed),
                        Err(error) => eprintln!("Failed to decode GTFS-Realtime feed: {error}"),
                    },
                    Err(error) => eprintln!("Failed to read polling response: {error}"),
                }
            }
            Err(error) => eprintln!("Polling request failed: {error}"),
        }
    }
}

fn log_vehicle_positions(feed: &FeedMessage) {
    let mut logged_vehicles = 0;

    println!(
        "GTFS-Realtime feed: version {}, timestamp {:?}.",
        feed.header.gtfs_realtime_version, feed.header.timestamp
    );

    for entity in &feed.entity {
        if entity.id != TEST_VEHICLE_ENTITY_ID {
            continue;
        }

        let Some(vehicle) = &entity.vehicle else {
            continue;
        };
        let Some(position) = vehicle.position else {
            continue;
        };

        if !is_valid_coordinate(position.latitude, position.longitude) {
            eprintln!("Skipping vehicle {} with invalid coordinates.", entity.id);
            continue;
        }

        let vehicle_id = vehicle
            .vehicle
            .as_ref()
            .and_then(|vehicle| vehicle.id.as_deref())
            .unwrap_or("unknown");
        let label = vehicle
            .vehicle
            .as_ref()
            .and_then(|vehicle| vehicle.label.as_deref())
            .unwrap_or("-");
        let route_id = vehicle
            .trip
            .as_ref()
            .and_then(|trip| trip.route_id.as_deref())
            .unwrap_or("-");

        println!(
            "Vehicle {vehicle_id} ({label}) | line {route_id} | lat {:.6}, lon {:.6} | bearing {:?} | speed {:?} m/s | stop sequence {:?} | updated {:?}",
            position.latitude,
            position.longitude,
            position.bearing,
            position.speed,
            vehicle.current_stop_sequence,
            vehicle.timestamp,
        );
        logged_vehicles += 1;
    }

    println!("Logged {logged_vehicles} vehicle positions.\n");
}

fn is_valid_coordinate(latitude: f32, longitude: f32) -> bool {
    latitude.is_finite()
        && longitude.is_finite()
        && (-90.0..=90.0).contains(&latitude)
        && (-180.0..=180.0).contains(&longitude)
}

// This covers only the GTFS-Realtime fields used by the test poller.
#[derive(Clone, PartialEq, Message)]
struct FeedMessage {
    #[prost(message, required, tag = "1")]
    header: FeedHeader,
    #[prost(message, repeated, tag = "2")]
    entity: Vec<FeedEntity>,
}

#[derive(Clone, PartialEq, Message)]
struct FeedHeader {
    #[prost(string, required, tag = "1")]
    gtfs_realtime_version: String,
    #[prost(uint64, optional, tag = "3")]
    timestamp: Option<u64>,
}

#[derive(Clone, PartialEq, Message)]
struct FeedEntity {
    #[prost(string, required, tag = "1")]
    id: String,
    #[prost(message, optional, tag = "4")]
    vehicle: Option<VehiclePosition>,
}

#[derive(Clone, PartialEq, Message)]
struct VehiclePosition {
    #[prost(message, optional, tag = "1")]
    trip: Option<TripDescriptor>,
    #[prost(message, optional, tag = "2")]
    position: Option<Position>,
    #[prost(uint32, optional, tag = "3")]
    current_stop_sequence: Option<u32>,
    #[prost(uint64, optional, tag = "5")]
    timestamp: Option<u64>,
    #[prost(message, optional, tag = "8")]
    vehicle: Option<VehicleDescriptor>,
}

#[derive(Clone, Copy, PartialEq, Message)]
struct Position {
    #[prost(float, required, tag = "1")]
    latitude: f32,
    #[prost(float, required, tag = "2")]
    longitude: f32,
    #[prost(float, optional, tag = "3")]
    bearing: Option<f32>,
    #[prost(float, optional, tag = "5")]
    speed: Option<f32>,
}

#[derive(Clone, PartialEq, Message)]
struct TripDescriptor {
    #[prost(string, optional, tag = "1")]
    trip_id: Option<String>,
    #[prost(string, optional, tag = "5")]
    route_id: Option<String>,
}

#[derive(Clone, PartialEq, Message)]
struct VehicleDescriptor {
    #[prost(string, optional, tag = "1")]
    id: Option<String>,
    #[prost(string, optional, tag = "2")]
    label: Option<String>,
}

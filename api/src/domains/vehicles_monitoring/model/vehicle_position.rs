use prost::Message;

#[derive(Clone, PartialEq, Message)]
pub(crate) struct VehiclePosition {
    #[prost(message, optional, tag = "1")]
    pub(crate) trip: Option<TripDescriptor>,

    #[prost(message, optional, tag = "2")]
    pub(crate) position: Option<Position>,

    #[prost(uint32, optional, tag = "3")]
    pub(crate) current_stop_sequence: Option<u32>,

    #[prost(uint64, optional, tag = "5")]
    pub(crate) timestamp: Option<u64>,

    #[prost(message, optional, tag = "8")]
    pub(crate) vehicle: Option<VehicleDescriptor>,
}

#[derive(Clone, Copy, PartialEq, Message)]
pub(crate) struct Position {
    #[prost(float, required, tag = "1")]
    pub(crate) latitude: f32,

    #[prost(float, required, tag = "2")]
    pub(crate) longitude: f32,

    #[prost(float, optional, tag = "3")]
    pub(crate) bearing: Option<f32>,

    #[prost(float, optional, tag = "5")]
    pub(crate) speed: Option<f32>,
}

#[derive(Clone, PartialEq, Message)]
pub(crate) struct VehicleDescriptor {
    #[prost(string, optional, tag = "1")]
    pub(crate) id: Option<String>,

    #[prost(string, optional, tag = "2")]
    pub(crate) label: Option<String>,

    #[prost(string, optional, tag = "3")]
    pub(crate) license_plate: Option<String>,
}

#[derive(Clone, PartialEq, Message)]
pub(crate) struct TripDescriptor {
    #[prost(string, optional, tag = "1")]
    pub(crate) trip_id: Option<String>,

    #[prost(string, optional, tag = "5")]
    pub(crate) route_id: Option<String>,
}
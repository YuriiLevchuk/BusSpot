use prost::Message;

use super::vehicle_position::VehiclePosition;

#[derive(Clone, PartialEq, Message)]
pub(crate) struct FeedMessage {
    #[prost(message, required, tag = "1")]
    pub(crate) header: FeedHeader,

    #[prost(message, repeated, tag = "2")]
    pub(crate) entity: Vec<FeedEntity>,
}

#[derive(Clone, PartialEq, Message)]
pub(crate) struct FeedHeader {
    #[prost(string, required, tag = "1")]
    pub(crate) gtfs_realtime_version: String,

    #[prost(uint64, optional, tag = "3")]
    pub(crate) timestamp: Option<u64>,
}

#[derive(Clone, PartialEq, Message)]
pub(crate) struct FeedEntity {
    #[prost(string, required, tag = "1")]
    pub(crate) id: String,

    #[prost(message, optional, tag = "4")]
    pub(crate) vehicle: Option<VehiclePosition>,
}
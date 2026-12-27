use prost::Message;

#[derive(Clone, PartialEq, Message)]
pub(super) struct FeedEntity {
    #[prost(string, required, tag = "1")]
    pub(super) id: String,
}

#[derive(Clone, PartialEq, Message)]
pub(super) struct FeedMessage {
    #[prost(message, required, tag = "1")]
    pub(super) header: FeedHeader,

    #[prost(message, repeated, tag = "2")]
    pub(super) entity: Vec<FeedEntity>,
}

#[derive(Clone, PartialEq, Message)]
pub(super) struct FeedHeader {
    #[prost(string, required, tag = "1")]
    pub(super) gtfs_realtime_version: String,

    #[prost(uint64, optional, tag = "3")]
    pub(super) timestamp: Option<u64>,
}
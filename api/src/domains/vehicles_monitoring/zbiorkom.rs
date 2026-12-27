use std::time::Duration;

use prost::Message;

use super::model::FeedMessage;
use crate::errors::AppError;

const ZBIORKOM_API_URL: &str =
    "https://api.zbiorkom.live/api6-open/czestochowa/gtfsRealtime/default/vehiclePositions";

pub(super) async fn fetch_positions(
    client: &reqwest::Client,
) -> Result<FeedMessage, AppError> {
    let response = client
        .get(ZBIORKOM_API_URL)
        .timeout(Duration::from_secs(5))
        .send()
        .await?
        .error_for_status()?;

    let bytes = response.bytes().await?;

    FeedMessage::decode(bytes.as_ref()).map_err(|error| {
        eprintln!("Failed to decode GTFS feed: {error}");
        AppError::InternalError
    })
}

// #[tokio::test]
// #[ignore = "Requires a live connection to Zbiorkom"]
// async fn test_fetch_positions() {
//     let client = reqwest::Client::new();
// 
//     let feed = fetch_positions(&client)
//         .await
//         .expect("Failed to fetch vehicle positions");
// 
//     println!("{feed:#?}");
// }
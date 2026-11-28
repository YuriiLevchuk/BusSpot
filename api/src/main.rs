mod domains;
mod config;
mod infrastructure;
mod errors;

use axum::{Router, routing::get};
use sqlx::{PgPool};
use crate::config::Config;
use crate::infrastructure::database;

#[tokio::main]
async fn main(){
    let config = Config::load();

    let database_pool = database::connect().await;

    let app = Router::<PgPool>::new()
        .nest("/api/stops", domains::stops::router())
        .route("/health", get(|| async { "Healthy" }))
        .with_state(database_pool);

    let listener =
        tokio::net::TcpListener::bind(
            ("0.0.0.0", config.port)
    ).await.unwrap();

    println!("Server is listening on: http://localhost:{}", config.port);

    axum::serve(listener, app).await.unwrap();
}

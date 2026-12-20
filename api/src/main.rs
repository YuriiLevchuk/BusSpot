mod config;
mod domains;
mod errors;
mod infrastructure;

use crate::config::Config;
use crate::infrastructure::database;
use axum::{Router, routing::get};
use sqlx::PgPool;

#[tokio::main]
async fn main() {
    let config = Config::load();

    let database_pool = database::connect(&config.database_url).await;

    sqlx::migrate!("./migrations")
        .run(&database_pool)
        .await
        .expect("Failed to migrate");

    let app = Router::<PgPool>::new()
        .nest("/api/stops", domains::stops::router())
        .nest("/api/users", domains::users::router())
        .route("/health", get(|| async { "Healthy" }))
        .with_state(database_pool);

    let listener = tokio::net::TcpListener::bind(("0.0.0.0", config.port))
        .await
        .unwrap();

    println!("Server is listening on: http://localhost:{}", config.port);

    axum::serve(listener, app).await.unwrap();
}

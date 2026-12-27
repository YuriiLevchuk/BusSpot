mod config;
mod domains;
mod errors;
mod infrastructure;
mod state;

use crate::config::Config;
use crate::infrastructure::database;
use crate::state::AppState;
use axum::{Router, routing::get};

#[tokio::main]
async fn main() {
    let config = Config::load();

    let database_pool = database::connect(&config.database_url).await;

    sqlx::migrate!("./migrations")
        .run(&database_pool)
        .await
        .expect("Failed to migrate");

    let app = Router::<AppState>::new()
        .nest("/api/stops", domains::stops::router())
        .nest("/api/users", domains::users::router())
        .nest("/api/vehicles", domains::vehicles::router())
        .nest("/api/auth", domains::auth::router())
        .nest("/api/positions", domains::vehicles_monitoring::router())
        .route("/health", get(|| async { "Healthy" }))
        .with_state(AppState {
            pool: database_pool,
            jwt_secret: config.jwt_secret,
            jwt_expiration_seconds: config.jwt_expiration_seconds,
        });

    let listener = tokio::net::TcpListener::bind(("0.0.0.0", config.port))
        .await
        .unwrap();

    println!("Server is listening on: http://localhost:{}", config.port);

    axum::serve(listener, app).await.unwrap();
}

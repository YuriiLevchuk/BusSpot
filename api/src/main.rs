mod domains;

use axum::{routing::get, Router};

#[tokio::main]
async fn main(){
    let app = Router::new()
        .nest("/api/stops", domains::stops::router())
        .route("/health", get(|| async { "Healthy" }));

    let listener =
        tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    println!("Server is listening on: http://localhost:3000");

    axum::serve(listener, app).await.unwrap();
}

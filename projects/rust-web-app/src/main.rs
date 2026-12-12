use axum::{routing::get, Router};

async fn home() -> &'static str {
    "Hello from Rust Docker!"
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(home));

    let listener = tokio::net::TcpListener::bind(
        "0.0.0.0:8080"
    )
    .await
    .unwrap();

    println!("Server started on port 8080");

    axum::serve(listener, app).await.unwrap();
}

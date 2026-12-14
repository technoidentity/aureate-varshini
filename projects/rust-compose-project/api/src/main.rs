use axum::{
    extract::State,
    http::StatusCode,
    routing::get,
    Json, Router,
};

use serde::Serialize;
use sqlx::{postgres::PgPoolOptions, PgPool};

#[derive(Serialize)]
struct Visitor {
    count: i64,
}

async fn visitor_count(
    State(pool): State<PgPool>,
) -> Result<Json<Visitor>, StatusCode> {
    let count = sqlx::query_scalar::<_, i64>(
        "UPDATE visitors
         SET count = count + 1
         WHERE id = 1
         RETURNING count",
    )
    .fetch_one(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(Visitor { count }))
}

#[tokio::main]
async fn main() {
    let database_url =
        std::env::var("DATABASE_URL")
            .expect("DATABASE_URL is missing");

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Database connection failed");

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS visitors (
            id INTEGER PRIMARY KEY,
            count BIGINT NOT NULL
        )",
    )
    .execute(&pool)
    .await
    .unwrap();

    sqlx::query(
        "INSERT INTO visitors (id, count)
         VALUES (1, 0)
         ON CONFLICT (id) DO NOTHING",
    )
    .execute(&pool)
    .await
    .unwrap();

    let app = Router::new()
        .route("/api", get(visitor_count))
        .with_state(pool);

    let listener =
        tokio::net::TcpListener::bind("0.0.0.0:3000")
            .await
            .unwrap();

    println!("Rust API running on port 3000");

    axum::serve(listener, app).await.unwrap();
}
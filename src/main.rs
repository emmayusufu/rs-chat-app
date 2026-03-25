use axum::{
    Extension, Json, Router,
    http::StatusCode,
    routing::{get, post},
};
use serde::Serialize;
use std::sync::Arc;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod db;
mod errors;
mod extractors;
mod handlers;
mod models;

pub struct AppState {
    pub db: sqlx::PgPool,
    pub jwt_secret: String,
}

#[derive(Serialize)]
struct ErrorResponse {
    error: String,
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .init();

    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let jwt_secret = std::env::var("JWT_SECRET").expect("JWT_SECRET must be set");

    let pool = db::create_pool(&database_url).await;

    sqlx::migrate!()
        .run(&pool)
        .await
        .expect("Migrations failed");

    let state = Arc::new(AppState {
        db: pool,
        jwt_secret: jwt_secret.clone(),
    });

    let app = Router::new()
        .route("/auth/register", post(handlers::auth::register))
        .route("/auth/login", post(handlers::auth::login))
        .route("/users", get(handlers::auth::list_users))
        .route(
            "/rooms",
            get(handlers::rooms::list_rooms).post(handlers::rooms::create_room),
        )
        .route("/rooms/{id}/join", post(handlers::rooms::join_room))
        .route(
            "/rooms/{id}/members",
            get(handlers::rooms::list_room_members),
        )
        .layer(Extension(jwt_secret.clone()))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
        .fallback(|| async {
            (
                StatusCode::NOT_FOUND,
                Json(ErrorResponse {
                    error: "not found".into(),
                }),
            )
        });

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    tracing::info!("Listening on port {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}

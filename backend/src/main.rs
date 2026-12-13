mod config;
mod error;
mod state;
mod routes;
mod handlers;

use sqlx::postgres::PgPoolOptions;
use tracing_subscriber::EnvFilter;

use crate::config::Config;
use crate::state::AppState;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let config = Config::from_env();

    let db = PgPoolOptions::new()
        .max_connections(10)
        .connect(&config.database_url)
        .await
        .expect("Failed to connect to database");

    sqlx::migrate!("./src/migrations")
        .run(&db)
        .await
        .expect("Failed to run migrations");

    tracing::info!("Database is ready");

    let state = AppState { db, jwt_secret: config.jwt_secret.clone() };

    let app = routes::router(state);

    let address = format!("0.0.0.0:{}", config.port);

    let listener = tokio::net::TcpListener::bind(&address).await.expect("Failed to bind the port to server");

    tracing::info!("listing on {address}");

    axum::serve(listener, app).await.expect("Failed to run server");

}

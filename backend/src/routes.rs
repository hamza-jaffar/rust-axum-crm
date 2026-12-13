use axum::{routing::get, Router};
use tower_http::{ trace::TraceLayer, cors::CorsLayer};

use crate::handlers::health::health;
use crate::state::AppState;

pub fn router(state: AppState) -> Router {
    let api = Router::new()
        .route("/health", get(health));

    Router::new()
        .nest("/api", api)
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
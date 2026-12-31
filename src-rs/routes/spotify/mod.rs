use axum::Router;
use axum::routing::{get, post};

mod authorize;
mod callback;
mod common;
mod refresh;
mod token;

/// Spotify OAuth and token routes.
pub fn router() -> Router {
    Router::new()
        .route("/authorize", get(authorize::handler))
        .route("/callback", get(callback::handler))
        .route("/refresh", post(refresh::handler))
        .route("/token", post(token::handler))
}

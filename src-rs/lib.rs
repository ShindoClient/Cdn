pub mod routes;
use axum::Router;

pub fn router() -> Router {
    Router::new().nest("/api", routes::router())
}

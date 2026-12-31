use axum::{extract::Query, http::StatusCode, response::IntoResponse, Json};
use serde::{Deserialize, Serialize};
use url::Url;

use super::common::env_config;

#[derive(Deserialize)]
pub(super) struct AuthorizeQuery {
    state: String,
    code_challenge: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AuthorizeResponse {
    authorization_url: String,
}

pub(super) async fn handler(Query(query): Query<AuthorizeQuery>) -> impl IntoResponse {
    let (Some(client_id), Some(redirect_uri)) = (env_config("SPOTIFY_CLIENT_ID"), env_config("SPOTIFY_REDIRECT_URI")) else {
        return (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error":"Spotify not configured"}))).into_response();
    };

    let mut url = Url::parse("https://accounts.spotify.com/authorize").expect("valid Spotify authorization URL");
    url.query_pairs_mut()
        .append_pair("client_id", &client_id)
        .append_pair("response_type", "code")
        .append_pair("redirect_uri", &redirect_uri)
        .append_pair("scope", "user-read-playback-state user-read-currently-playing")
        .append_pair("state", &query.state)
        .append_pair("code_challenge_method", "S256")
        .append_pair("code_challenge", &query.code_challenge);

    (StatusCode::OK, Json(AuthorizeResponse { authorization_url: url.to_string() })).into_response()
}

use axum::{http::StatusCode, response::{IntoResponse, Response}, Json};
use serde::{Deserialize, Serialize};

use super::common::{env_config, spotify_client, SpotifyTokenResponse};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct RefreshRequest { refresh_token: String }

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RefreshSuccess { access_token: String, refresh_token: String, expires_in: u64 }

pub(super) async fn handler(Json(request): Json<RefreshRequest>) -> Response {
    let Some(client_id) = env_config("SPOTIFY_CLIENT_ID") else {
        return (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error":"Spotify not configured"}))).into_response();
    };
    let client = match spotify_client() {
        Ok(client) => client,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error":"Refresh failed"}))).into_response(),
    };
    let response = match client.post("https://accounts.spotify.com/api/token")
        .form(&[("grant_type", "refresh_token"), ("client_id", client_id.as_str()), ("refresh_token", request.refresh_token.as_str())])
        .send().await {
        Ok(response) => response,
        Err(error) => { eprintln!("[Spotify Refresh] Failed: {error}"); return (StatusCode::BAD_GATEWAY, Json(serde_json::json!({"error":"Refresh failed"}))).into_response(); }
    };
    let status = response.status();
    let data = match response.json::<SpotifyTokenResponse>().await {
        Ok(data) => data,
        Err(_) => return (StatusCode::BAD_GATEWAY, Json(serde_json::json!({"error":"Invalid Spotify response"}))).into_response(),
    };
    let Some(access_token) = data.access_token.filter(|_| status.is_success()) else {
        eprintln!("[Spotify Refresh] Failed: {}", data.error_description.as_deref().or(data.error.as_deref()).unwrap_or("unknown Spotify error"));
        return (StatusCode::UNAUTHORIZED, Json(serde_json::json!({"error":"Refresh failed"}))).into_response();
    };
    (StatusCode::OK, Json(RefreshSuccess { access_token, refresh_token: data.refresh_token.unwrap_or(request.refresh_token), expires_in: data.expires_in.unwrap_or(3600) })).into_response()
}

use axum::{http::StatusCode, response::{IntoResponse, Response}, Json};
use serde::{Deserialize, Serialize};

use super::common::{env_config, spotify_client, SpotifyTokenResponse};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct TokenRequest {
    code: String,
    code_verifier: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TokenSuccess {
    access_token: String,
    refresh_token: String,
    expires_in: u64,
}

pub(super) async fn handler(Json(request): Json<TokenRequest>) -> Response {
    let Some(redirect_uri) = env_config("SPOTIFY_REDIRECT_URI") else {
        return (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error":"Spotify not configured"}))).into_response();
    };
    let Some(client_id) = env_config("SPOTIFY_CLIENT_ID") else {
        return (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error":"Spotify not configured"}))).into_response();
    };
    let client = match spotify_client() {
        Ok(client) => client,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error":"Token exchange failed"}))).into_response(),
    };
    let response = match client.post("https://accounts.spotify.com/api/token")
        .form(&[("grant_type", "authorization_code"), ("client_id", client_id.as_str()), ("code", request.code.as_str()), ("redirect_uri", redirect_uri.as_str()), ("code_verifier", request.code_verifier.as_str())])
        .send().await {
        Ok(response) => response,
        Err(error) => { eprintln!("[Spotify Token] Exchange failed: {error}"); return (StatusCode::BAD_GATEWAY, Json(serde_json::json!({"error":"Token exchange failed"}))).into_response(); }
    };
    let status = response.status();
    let data = match response.json::<SpotifyTokenResponse>().await {
        Ok(data) => data,
        Err(_) => return (StatusCode::BAD_GATEWAY, Json(serde_json::json!({"error":"Invalid Spotify response"}))).into_response(),
    };
    let Some(access_token) = data.access_token.filter(|_| status.is_success()) else {
        eprintln!("[Spotify Token] Exchange failed: {}", data.error_description.as_deref().or(data.error.as_deref()).unwrap_or("unknown Spotify error"));
        return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"error":"Token exchange failed"}))).into_response();
    };
    (StatusCode::OK, Json(TokenSuccess { access_token, refresh_token: data.refresh_token.unwrap_or_default(), expires_in: data.expires_in.unwrap_or(3600) })).into_response()
}

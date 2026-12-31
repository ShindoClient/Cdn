use axum::{extract::Query, response::{IntoResponse, Redirect, Response}};
use std::collections::HashMap;

use super::common::local_callback_url;

pub(super) async fn handler(Query(query): Query<HashMap<String, String>>) -> Response {
    if let Some(error) = query.get("error") {
        let location = local_callback_url(&[("error", error)]);
        return Redirect::temporary(&location).into_response();
    }
    let (Some(code), Some(state)) = (query.get("code"), query.get("state")) else {
        let location = local_callback_url(&[("error", "invalid_callback")]);
        return Redirect::temporary(&location).into_response();
    };
    let location = local_callback_url(&[("code", code), ("state", state)]);
    Redirect::temporary(&location).into_response()
}

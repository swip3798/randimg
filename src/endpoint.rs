use std::sync::LazyLock;

use anyhow::Context;
use axum::{body::Body, extract::MatchedPath, http::StatusCode, response::Response};
use reqwest::Client;

use crate::config::{CONFIG, PATH_ENDPOINT_INDEX};

static CLIENT: LazyLock<Client> = LazyLock::new(|| Client::new());

pub async fn endpoint(path: MatchedPath) -> Result<Response, StatusCode> {
    let endpoint = PATH_ENDPOINT_INDEX
        .get(path.as_str())
        .map(|en| CONFIG.endpoints.get(en))
        .flatten();
    if endpoint.is_none() {
        return Err(StatusCode::NOT_FOUND);
    }

    let endpoint = endpoint.unwrap();
    if endpoint.urls.is_empty() {
        return Err(StatusCode::INTERNAL_SERVER_ERROR);
    }

    let url_idx = rand::random_range(0..endpoint.urls.len());
    let url = &endpoint.urls[url_idx];
    let res = CLIENT
        .get(url)
        .send()
        .await
        .with_context(|| "Upstream failed")
        .map_err(|_| StatusCode::BAD_GATEWAY)?;
    let status = res.status();

    let stream = res.bytes_stream();
    let response = Response::builder()
        .status(status)
        .body(Body::from_stream(stream))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(response)
}

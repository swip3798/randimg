use std::sync::LazyLock;

use anyhow::Context;
use axum::{
    Json,
    body::Body,
    extract::MatchedPath,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use reqwest::Client;
use serde::Serialize;

use crate::config::{CONFIG, PATH_ENDPOINT_INDEX};

static CLIENT: LazyLock<Client> = LazyLock::new(Client::new);

pub async fn endpoint(path: MatchedPath) -> Result<Response, StatusCode> {
    log::info!("Called image endpoint {:?}", path.as_str());
    let endpoint = PATH_ENDPOINT_INDEX
        .get(path.as_str())
        .and_then(|en| CONFIG.endpoints.get(en));
    if endpoint.is_none() {
        return Err(StatusCode::NOT_FOUND);
    }

    let endpoint = endpoint.unwrap();
    if endpoint.urls.is_empty() {
        return Err(StatusCode::INTERNAL_SERVER_ERROR);
    }

    let url_idx = rand::random_range(0..endpoint.urls.len());
    let url = &endpoint.urls[url_idx];
    log::info!("Selected image {url:?}",);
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

#[derive(Serialize)]
struct JsonResponse<'s> {
    url: &'s str,
}

pub async fn json_endpoint(path: MatchedPath) -> Result<Response, StatusCode> {
    let path = path.as_str().trim_end_matches("/json");
    log::info!("Called json endpoint {:?}", path);
    let endpoint = PATH_ENDPOINT_INDEX
        .get(path)
        .and_then(|en| CONFIG.endpoints.get(en));
    if endpoint.is_none() {
        return Err(StatusCode::NOT_FOUND);
    }
    let endpoint = endpoint.unwrap();

    let url_idx = rand::random_range(0..endpoint.urls.len());
    let url = &endpoint.urls[url_idx];
    log::info!("Selected image {url:?}",);

    Ok(Json(JsonResponse { url }).into_response())
}

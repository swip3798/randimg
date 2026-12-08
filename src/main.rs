pub mod config;
pub mod endpoint;

use anyhow::Context;
use axum::{Router, routing::get};

use crate::config::CONFIG;

#[tokio::main]
async fn main() {
    let mut app = Router::new();

    for endpoint in CONFIG.endpoints.values() {
        app = app.route(&endpoint.path, get(endpoint::endpoint));
        println!("{}/json", endpoint.path);
        app = app.route(
            &format!("{}/json", endpoint.path),
            get(endpoint::json_endpoint),
        );
    }
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .with_context(|| "Binding the TCP Listener failed")
        .unwrap();
    axum::serve(listener, app)
        .await
        .with_context(|| "The running web server crashed")
        .unwrap();
}

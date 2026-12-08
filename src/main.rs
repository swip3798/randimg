pub mod config;
pub mod endpoint;

use anyhow::Context;
use axum::{Router, routing::get};
use log::LevelFilter;
use simplelog::{Config, SimpleLogger};

use crate::config::CONFIG;

#[tokio::main]
async fn main() {
    let _ = SimpleLogger::init(LevelFilter::Info, Config::default());
    log::info!("Starting up randimg...");
    let mut app = Router::new();

    for endpoint in CONFIG.endpoints.values() {
        app = app.route(&endpoint.path, get(endpoint::endpoint));
        app = app.route(
            &format!("{}/json", endpoint.path),
            get(endpoint::json_endpoint),
        );
        log::info!("Registered path for random images {:?}", endpoint.path);
    }

    log::info!("Bind to http://0.0.0.0:3000...");
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .with_context(|| "Binding the TCP Listener failed")
        .unwrap();
    log::info!("Serving...");
    axum::serve(listener, app)
        .await
        .with_context(|| "The running web server crashed")
        .unwrap();
}

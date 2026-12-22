use axum::{
    extract::{Request, State},
    http::{Method, StatusCode},
    middleware::{self, Next},
    response::Response,
    routing::{get, post},
    Json, Router,
};

use crate::wol::wake;
use super::is_server_running;
use tower_http::services::{
    ServeDir,
    ServeFile,
};

#[tokio::main]
pub async fn run() {
    let static_dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src/web/static");
    let index = format!("{static_dir}/index.html");

    let app = Router::new()
        .route("/wake", post(post_wake))
        .route("/status", get(get_status))
        .fallback_service(ServeDir::new(static_dir).fallback(ServeFile::new(index)));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn post_wake() -> Result<&'static str, StatusCode>{
    if is_server_running::check_if_online("devices.json", "server1").is_ok() {
        return Ok("Server online")
    }

    wake::run("devices.json", "server1").map_err(|e| {
        eprintln!("error at wake: {}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })
}

async fn get_status() -> String {
    match is_server_running::check_if_online("devices.json", "server1") {
        Ok(msg) => format!("OK: {msg}"),
        Err(err) => format!("ERR: {err}"),
    }
}

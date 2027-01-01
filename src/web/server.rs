use axum::{
    extract::{Request, State, ConnectInfo},
    http::{Method, StatusCode},
    middleware::{self, Next},
    response::Response,
    routing::{get, post},
    Json, Router,
};
use std::net::SocketAddr;

use std::sync::Arc;
use std::collections::HashSet;
use std::net::IpAddr;

use crate::wol::{wake, json_handler};
use super::is_server_running;

use tower_http::services::{
    ServeDir,
    ServeFile,
};



#[tokio::main]
pub async fn run(){
    let static_dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src/web/static");
    let index = format!("{static_dir}/index.html");

    //Read IPs from config
    let ips = json_handler::read_allowed_sender_ips("devices.json")
        .expect("Erlaubte IPs konnten nicht gelesen werden");
    let allowed: Arc<HashSet<IpAddr>> = Arc::new(ips);

    let app = Router::new()
        .route("/wake", post(post_wake))
        .route("/status", get(get_status))
        .fallback_service(ServeDir::new(static_dir).fallback(ServeFile::new(index)))
        .layer(middleware::from_fn_with_state(allowed, is_device_allowed));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app.into_make_service_with_connect_info::<SocketAddr>()).await.unwrap();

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

async fn is_device_allowed(
    State(allowed): State<Arc<HashSet<IpAddr>>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    if !allowed.contains(&peer.ip().to_canonical()) {
        return Err(StatusCode::FORBIDDEN);
    }

    Ok(next.run(req).await)
}

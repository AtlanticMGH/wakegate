use axum::{
    http::StatusCode,
    routing::{get, post},
    Router,
};
use crate::wol::wake;
use super::is_server_running;


#[tokio::main]
pub async fn run() {
    let app = Router::new()
        .route("/", get(root))
        .route("/wake", post(post_wake))
        .route("/status", get(get_status));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}



async fn root() -> &'static str{
    "root"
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

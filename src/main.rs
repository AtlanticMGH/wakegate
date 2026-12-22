mod wol;

mod web;
use web::server;
use web::is_server_running;

fn main() {
    server::run();
    //is_server_running::check_if_online();
}

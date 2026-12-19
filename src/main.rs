mod wol;

mod web;
use web::server;

fn main() {
    server::run();

}

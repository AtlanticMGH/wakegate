mod wol;
use wol::udp_socket;
use wol::json_handler;

fn main() {
    let mac = match json_handler::read_device_mac("devices.json", "server1"){
        Ok(mac) => mac,
        Err(e) => {
            eprintln!("Error {}", e);
            return;
        }
    };

    let ip = match json_handler::read_device_ip("devices.json", "server1"){
        Ok(ip) => ip,
        Err(e) => {
            eprintln!("Error {}", e);
            return;
        }
    };
    let sent = match udp_socket::socket_main(mac, &ip){
        Ok(()) => println!("Magic packet sent"),
        Err(e) => eprintln!("Error sending magic packet!"),
    };
}

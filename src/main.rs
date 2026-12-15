mod udp_socket;
mod json_handler;

fn main() {
    let mac_str = json_handler::read_device_mac("devices.json", "server1");
    let ip = json_handler::read_device_ip("devices.json", "server1");
    let mac = json_handler::parse_mac(&mac_str);

    udp_socket::socket_main(mac, &ip);
}

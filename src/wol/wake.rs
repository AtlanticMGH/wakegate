use super::json_handler;
use super::udp_socket;

pub fn run(file_name: &str, device_name: &str) -> Result<&'static str, String>{
    let mac = match json_handler::read_device_mac(file_name, device_name){
        Ok(mac) => mac,
        Err(e) => return Err(format!("Error reading MAC {}", e))
    };

    let ip = match json_handler::read_device_broadcast(file_name, device_name){
        Ok(ip) => ip,
        Err(e) => return Err(format!("Error reading IP {}", e))
    };

    let sent = match udp_socket::socket_main(mac, &ip){
        Ok(()) => "Magic packet sent",
        Err(e) => return Err(format!("Error sending magic packet {}", e))
    };

    Ok(sent)
}

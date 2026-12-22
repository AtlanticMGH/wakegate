use std::time::Duration;
use std::net::IpAddr;
use crate::wol::json_handler;

pub fn check_if_online(file_name: &str, device_name: &str) -> Result<String, String> {
    let ip = match json_handler::read_device_ip(file_name, device_name){
        Ok(ip) => ip,
        Err(e) => return Err(format!("Error reading IP {}", e))
    };

    let addr: IpAddr = ip.trim().parse().map_err(|e| format! ("Invalid IP '{}': {}", ip, e))?;
    let data = [0,0,0,0];

    let timeout = Duration::from_secs(2);
    let options = ping_rs::PingOptions { ttl: 128, dont_fragment: true };
    let result = ping_rs::send_ping(&addr, timeout, &data, Some(&options));
    match result {
        Ok(reply) => Ok(format!("Reply from {}: bytes={} time={}ms TTL={}", reply.address, data.len(), reply.rtt, options.ttl)),
        Err(e) => Err(format!("{:?}", e)),
    }
}

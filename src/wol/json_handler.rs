use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::BufReader;
use std::net::IpAddr;

#[derive(Debug, Deserialize, Clone)]
struct TargetDevice {
    mac: String,
    ip: String,
    broadcast: String,
}

#[derive(Debug, Deserialize, Clone)]
struct SenderDevice {
    tailscale_ipv4: String,
}

#[derive(Debug, Deserialize)]
struct Root {
    wol_target_devices: HashMap<String, TargetDevice>,
    wol_sender_devices: HashMap<String, SenderDevice>,
}

fn load_root(path: &str) -> Result<Root, String> {
    let file = File::open(path).map_err(|e| format!("File not found: {}", e))?;
    serde_json::from_reader(BufReader::new(file))
        .map_err(|e| format!("Invalid json: {}", e))
}

fn load_target_device(path: &str, name: &str) -> Result<TargetDevice, String> {
    let root = load_root(path)?;
    root.wol_target_devices
        .get(name)
        .cloned()
        .ok_or_else(|| format!("Target device '{}' not found", name))
}

fn load_sender_device(path: &str, name: &str) -> Result<SenderDevice, String> {
    let root = load_root(path)?;
    root.wol_sender_devices
        .get(name)
        .cloned()
        .ok_or_else(|| format!("Sender device '{}' not found", name))
}

pub fn read_device_mac(path: &str, name: &str) -> Result<[u8;6], String> {
    let device = load_target_device(path, name)?;
    parse_mac(&device.mac)
}

pub fn read_device_ip(path: &str, name: &str) -> Result<String, String> {
    let device = load_target_device(path, name)?;
    Ok(device.ip)
}

pub fn read_device_broadcast(path: &str, name: &str) -> Result<String, String> {
    let device = load_target_device(path, name)?;
    Ok(device.broadcast)
}

pub fn read_sender_tailscale_ipv4(path: &str, name: &str) -> Result<String, String> {
    let device = load_sender_device(path, name)?;
    Ok(device.tailscale_ipv4)
}

pub fn parse_mac(mac_str: &str) -> Result<[u8; 6], String> {
    let bytes: Vec<u8> = mac_str
        .split(':')
        .map(|part| {
            if part.len() != 2 || !part.bytes().all(|b| b.is_ascii_hexdigit()){
                return Err(format!("Invalid part '{}': must be exactly 2 hex digits", part));
            }
            u8::from_str_radix(part.trim(), 16)
                .map_err(|e| format!("Invalid part '{}': {}", part, e))
        })
        .collect::<Result<_, _>>()?;

    let mac: [u8; 6] = bytes
        .try_into()
        .map_err(|v: Vec<u8>| format!("MAC has to consist of 6 Bytes, but {} were given", v.len()))?;

    if mac == [0x00; 6]{
        return Err("MAC cannot be all 0".to_string());
    }else if mac[0] % 2 != 0{
        return Err("MAC address is not valid, first value cannot be odd".to_string());
    }

    Ok(mac)
}

pub fn read_allowed_sender_ips(path: &str) -> Result<HashSet<IpAddr>, String> {
    let root = load_root(path)?;
    let mut ips = HashSet::new();

    for(name, device) in &root.wol_sender_devices {
        let ip: IpAddr = device
            .tailscale_ipv4
            .parse()
            .map_err(|e| format!("Invalid IP '{}': {}", name, e))?;

        ips.insert(ip);
    };
    Ok(ips)
}


//unused at the moment, keeping it because it may be helpful in the future
/*pub fn check_valid_ip(ip_str: &str) -> Result<Vec<u8>, ParseIntError> {
    let mut ip = Vec::new();
    let parts = ip_str.split(".");
    for part in parts{
        ip.push(part.parse::<u8>()?);
    }
    Ok(ip)
}*/


//-------------tests-------------
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_mac_works() {
        let mac = "1a:2b:3c:4d:5e:6f";
        let result = parse_mac(&mac).unwrap();
        assert_eq!(result, [0x1a, 0x2b, 0x3c, 0x4d, 0x5e, 0x6f]);
    }

    #[test]
    fn read_device_mac_works() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/test-devices.json");
        let mac1 = read_device_mac(path, "server1").unwrap();
        let mac2 = read_device_mac(path, "server2").unwrap();

        let mac_err1 = read_device_mac(path, "server3");
        let mac_err2 = read_device_mac(path, "server4");
        let mac_err3 = read_device_mac(path, "server5");
        let mac_err4 = read_device_mac(path, "server6");
        let mac_err5 = read_device_mac(path, "server7");

        assert_eq!(mac1, [0x1a, 0x2b, 0x3c, 0x4d, 0x5e, 0x6f]);
        assert_eq!(mac2, [0xf6, 0xe5, 0xd4, 0xc3, 0xb2, 0xa1]);
        assert_eq!(mac_err1.unwrap_err(), "Invalid part '1aa': must be exactly 2 hex digits");
        assert_eq!(mac_err2.unwrap_err(), "MAC address is not valid, first value cannot be odd");
        assert_eq!(mac_err3.unwrap_err(), "MAC cannot be all 0");
        assert_eq!(mac_err4.unwrap_err(), "MAC address is not valid, first value cannot be odd");
        assert_eq!(mac_err5.unwrap_err(), "Invalid part 'fh': must be exactly 2 hex digits");
    }

    #[test]
    fn read_device_ip_works() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/test-devices.json");
        let ip1 = read_device_ip(path, "server1").unwrap();
        let ip2 = read_device_ip(path, "server2").unwrap();

        //for later implementation
        //let ip_err = read_device_mac(path, "server3");

        assert_eq!(ip1, "192.0.2.1");
        assert_eq!(ip2, "198.51.100.2");
    }

}

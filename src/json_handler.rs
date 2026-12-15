use serde::Deserialize;
use std::collections::HashMap;
use std::fs::File;
use std::io::BufReader;

#[derive(Debug, Deserialize)]
struct Device {
    mac: String,
    ip: String,
}

#[derive(Debug, Deserialize)]
struct Root {
    devices: HashMap<String, Device>,
}

pub fn read_device_mac(path: &str, name: &str) -> String {
    let file = File::open(path).expect("File not found");
    let reader = BufReader::new(file);
    let root: Root = serde_json::from_reader(reader).expect("Invalid json");

    root.devices
        .get(name)
        .expect("Device not found")
        .mac
        .clone()
}

pub fn read_device_ip(path: &str, name: &str) -> String {
    let file = File::open(path).expect("File not found");
    let reader = BufReader::new(file);
    let root: Root = serde_json::from_reader(reader).expect("Invalid json");

    root.devices
        .get(name)
        .expect("Device not found")
        .ip
        .clone()
}

pub fn parse_mac(mac_str: &str) -> [u8; 6] {
    let bytes: Vec<u8> = mac_str
        .split(':')
        .map(|part| u8::from_str_radix(part.trim(), 16).unwrap())
        .collect();

    bytes.try_into().expect("MAC address must consist of exactly 6 bytes")
}


//unused at the moment, keeping it because it may be helpful in the future
pub fn parse_ip(ip_str: &str) -> Vec<u8> {
    let mut ip = Vec::new();
    let parts = ip_str.split(".");
    for part in parts{
        ip.push(part.parse::<u8>().unwrap());
    }
    ip
}




//-------------tests-------------
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_mac_works() {
        let mac = "1a:2b:3c:4d:5e:6f";
        let result = parse_mac(&mac);
        assert_eq!(result, [0x1a, 0x2b, 0x3c, 0x4d, 0x5e, 0x6f]);
    }

    #[test]
    fn read_device_mac_works() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/devices.json");
        let mac1 = read_device_mac(path, "server1");
        let mac2 = read_device_mac(path, "server2");

        //for later implementation
        //let mac_err = read_device_mac(path, "server3");

        assert_eq!(mac1, "1a:2b:3c:4d:5e:6f");
        assert_eq!(mac2, "f6:e5:d4:c3:b2:a1");
    }

    #[test]
    fn read_device_ip_works() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/devices.json");
        let ip1 = read_device_ip(path, "server1");
        let ip2 = read_device_ip(path, "server2");

        //for later implementation
        //let ip_err = read_device_mac(path, "server3");

        assert_eq!(ip1, "192.0.2.1");
        assert_eq!(ip2, "198.51.100.2");
    }

}

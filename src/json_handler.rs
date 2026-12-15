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

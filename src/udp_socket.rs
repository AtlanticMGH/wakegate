use std::net::UdpSocket;

pub fn socket_main(mac: [u8; 6], ip: &str) -> std::io::Result<()> {
    {
        //0.0.0.0 = some sender from network, :0 = look for free port, unwrap() = Ok()
        let socket = UdpSocket::bind("0.0.0.0:0").unwrap();

        socket.set_broadcast(true).expect("set_broadcast should succeed");
        let packet = build_magic_packet(mac);
        let target = format!("{}:9", ip.trim());

        let send = socket.send_to(&packet, &target).unwrap();
    }
     // the socket is closed herei
    Ok(())
}

pub fn build_magic_packet(mac: [u8; 6]) -> Vec<u8> {
    let mut packet = Vec::new();
    packet.extend_from_slice(&[255,255,255,255,255,255]);

    for _ in 1..17{
        packet.extend_from_slice(&mac);
    }
    packet
}



//-------------tests-------------
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn building_magic_packet_works() {
        let mac = [0x40, 0x8d, 0x5c, 0xa4, 0x2b, 0xd6];
        let result = build_magic_packet(mac);
        assert_eq!(result.len(), 102);
    }
}

use base64::{engine::general_purpose, Engine};
use color_eyre::eyre::{self, Result};
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4};

pub struct Gamecode {}

impl Gamecode {
    pub fn encode(ip: &str, port: &str) -> Result<String> {
        let ip: Ipv4Addr = ip.parse()?;
        let ip_bytes = ip.octets();
        let port: u16 = port.parse()?;
        let port_bytes = port.to_be_bytes();

        let mut data = Vec::with_capacity(6);
        data.extend_from_slice(&ip_bytes);
        data.extend_from_slice(&port_bytes);

        Ok(general_purpose::STANDARD.encode(&data))
    }

    pub fn decode(encoded: &str) -> Result<SocketAddr> {
        let decoded = general_purpose::STANDARD.decode(encoded)?;
        if decoded.len() != 6 {
            return Err(eyre::eyre!("Invalid gamecode"));
        }

        let ip = Ipv4Addr::new(decoded[0], decoded[1], decoded[2], decoded[3]);
        let port = u16::from_be_bytes([decoded[4], decoded[5]]);

        Ok(SocketAddr::V4(SocketAddrV4::new(ip, port)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4};

    #[test]
    fn test_encode() {
        let encoded = Gamecode::encode("127.0.0.1", "8080").unwrap();
        assert_eq!(encoded, "fwAAAR+Q");
    }

    #[test]
    fn test_decode() {
        let socket_addr = Gamecode::decode("fwAAAR+Q").unwrap();
        let expected = SocketAddr::V4(SocketAddrV4::new(
            "127.0.0.1".parse::<Ipv4Addr>().unwrap(),
            8080,
        ));
        assert_eq!(socket_addr, expected);
    }

    #[test]
    fn test_roundtrip() {
        let ip = "192.168.1.100";
        let port = "12345";
        let encoded = Gamecode::encode(ip, port).unwrap();
        let decoded = Gamecode::decode(&encoded).unwrap();
        let expected_ip: Ipv4Addr = ip.parse().unwrap();
        let expected_port: u16 = port.parse().unwrap();
        let expected = SocketAddr::V4(SocketAddrV4::new(expected_ip, expected_port));
        assert_eq!(decoded, expected);
    }

    #[test]
    fn test_invalid_code() {
        let invalid = "invalid";
        assert!(Gamecode::decode(invalid).is_err());
    }
}

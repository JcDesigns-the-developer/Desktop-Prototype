#![no_std]
#![forbid(unsafe_code)]
//! Small, allocation-free network wire-format primitives.
//! This is not yet a complete TCP/IP stack or a network device driver.
//! Parse only what the packet actually contains; malformed frames don't get a free pass, nya~ ♡

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PacketError {
    Truncated,
    UnsupportedEtherType,
    InvalidHeader,
    InvalidLength,
    InvalidChecksum,
    Fragmented,
    UnsupportedProtocol,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MacAddress(pub [u8; 6]);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EthernetFrame<'a> {
    pub destination: MacAddress,
    pub source: MacAddress,
    pub ether_type: u16,
    pub payload: &'a [u8],
}

impl<'a> EthernetFrame<'a> {
    pub fn parse(bytes: &'a [u8]) -> Result<Self, PacketError> {
        if bytes.len() < 14 { return Err(PacketError::Truncated); }
        let destination = MacAddress(bytes[0..6].try_into().map_err(|_| PacketError::Truncated)?);
        let source = MacAddress(bytes[6..12].try_into().map_err(|_| PacketError::Truncated)?);
        let ether_type = u16::from_be_bytes([bytes[12], bytes[13]]);
        Ok(Self { destination, source, ether_type, payload: &bytes[14..] })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Ipv4Packet<'a> {
    pub source: [u8; 4],
    pub destination: [u8; 4],
    pub protocol: u8,
    pub ttl: u8,
    pub payload: &'a [u8],
}

impl<'a> Ipv4Packet<'a> {
    pub fn parse(bytes: &'a [u8]) -> Result<Self, PacketError> {
        if bytes.len() < 20 { return Err(PacketError::Truncated); }
        if bytes[0] >> 4 != 4 { return Err(PacketError::InvalidHeader); }
        let header_len = ((bytes[0] & 0x0f) as usize) * 4;
        if header_len < 20 || header_len > bytes.len() { return Err(PacketError::InvalidHeader); }
        let total_len = u16::from_be_bytes([bytes[2], bytes[3]]) as usize;
        if total_len < header_len || total_len > bytes.len() { return Err(PacketError::InvalidLength); }
        let flags_fragment = u16::from_be_bytes([bytes[6], bytes[7]]);
        if flags_fragment & 0x3fff != 0 { return Err(PacketError::Fragmented); }
        if internet_checksum(&bytes[..header_len]) != 0 { return Err(PacketError::InvalidChecksum); }
        Ok(Self {
            source: bytes[12..16].try_into().map_err(|_| PacketError::Truncated)?,
            destination: bytes[16..20].try_into().map_err(|_| PacketError::Truncated)?,
            protocol: bytes[9],
            ttl: bytes[8],
            payload: &bytes[header_len..total_len],
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UdpDatagram<'a> {
    pub source_port: u16,
    pub destination_port: u16,
    pub payload: &'a [u8],
}

impl<'a> UdpDatagram<'a> {
    pub fn parse(bytes: &'a [u8]) -> Result<Self, PacketError> {
        if bytes.len() < 8 { return Err(PacketError::Truncated); }
        let length = u16::from_be_bytes([bytes[4], bytes[5]]) as usize;
        if length < 8 || length > bytes.len() { return Err(PacketError::InvalidLength); }
        Ok(Self {
            source_port: u16::from_be_bytes([bytes[0], bytes[1]]),
            destination_port: u16::from_be_bytes([bytes[2], bytes[3]]),
            payload: &bytes[8..length],
        })
    }
}

pub fn internet_checksum(bytes: &[u8]) -> u16 {
    let mut sum = 0u32;
    let mut chunks = bytes.chunks_exact(2);
    for chunk in &mut chunks {
        sum = sum.wrapping_add(u16::from_be_bytes([chunk[0], chunk[1]]) as u32);
    }
    if let Some(&last) = chunks.remainder().first() {
        sum = sum.wrapping_add((last as u32) << 8);
    }
    while (sum >> 16) != 0 {
        sum = (sum & 0xffff) + (sum >> 16);
    }
    !(sum as u16)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ethernet_parser_extracts_addresses_and_payload() {
        let frame = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 0x08, 0x00, 0xaa];
        let parsed = EthernetFrame::parse(&frame).unwrap();
        assert_eq!(parsed.ether_type, 0x0800);
        assert_eq!(parsed.payload, &[0xaa]);
    }

    #[test]
    fn udp_parser_checks_length() {
        let packet = [0x1f, 0x90, 0x00, 0x35, 0x00, 0x0a, 0, 0, 1, 2];
        let parsed = UdpDatagram::parse(&packet).unwrap();
        assert_eq!(parsed.source_port, 8080);
        assert_eq!(parsed.destination_port, 53);
        assert_eq!(parsed.payload, &[1, 2]);
        assert_eq!(UdpDatagram::parse(&packet[..7]), Err(PacketError::Truncated));
    }

    #[test]
    fn checksum_of_validated_header_is_zero() {
        let header = [0x45, 0, 0, 20, 0, 0, 0, 0, 64, 1, 0x7c, 0xe7, 127, 0, 0, 1, 127, 0, 0, 1];
        assert_eq!(internet_checksum(&header), 0);
    }

    #[test]
    fn ipv4_parser_rejects_truncated_header() {
        assert_eq!(Ipv4Packet::parse(&[0x45; 10]), Err(PacketError::Truncated));
    }
}

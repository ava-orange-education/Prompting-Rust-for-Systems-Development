#[repr(C)]
struct PacketHeader {
    type_: u8,
    length: u16,
}

fn parse_packet(buf: &[u8]) -> Result<(u8, &[u8]), ParseError> {
    if buf.len() < std::mem::size_of::<PacketHeader>() {
        return Err(ParseError::BufferTooSmall);
    }

    let packet_type = buf[0];
    let length = u16::from_le_bytes([buf[1], buf[2]]);

    let data_start = std::mem::size_of::<PacketHeader>();
    let data_end = data_start + length as usize;

    if buf.len() < data_end {
        return Err(ParseError::InvalidLength);
    }

    Ok((packet_type, &buf[data_start..data_end]))
}

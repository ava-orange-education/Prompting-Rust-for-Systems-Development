struct Record {
    id: u64,            // 8 bytes, offset 0
    timestamp: i64,     // 8 bytes, offset 8
    score: u32,         // 4 bytes, offset 16
    active: bool,       // 1 byte, offset 20
    flags: u8,          // 1 byte, offset 21
    // 2 bytes padding to align to 8 bytes
}

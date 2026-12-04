struct Record {
    active: bool,       // 1 byte
    id: u64,            // 8 bytes
    score: u32,         // 4 bytes
    flags: u8,          // 1 byte
    timestamp: i64,     // 8 bytes
}

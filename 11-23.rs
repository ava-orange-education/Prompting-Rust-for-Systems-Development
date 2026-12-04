struct RecordCore {
    id: u64,
    active: bool,
}

struct RecordMetadata {
    score: u32,
    flags: u8,
    timestamp: i64,
}

struct Record {
    core: RecordCore,
    metadata: Box<RecordMetadata>,  // heap-allocated, not cached
}

use string_cache::DefaultAtom;

pub struct Record {
    id: u64,
    category: DefaultAtom,  // interned string
    // ...
}

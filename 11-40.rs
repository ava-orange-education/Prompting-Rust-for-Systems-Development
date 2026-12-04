use string_cache::DefaultAtom;

pub enum JsonValue {
    // ...
    Object(HashMap<DefaultAtom, JsonValue>),
}

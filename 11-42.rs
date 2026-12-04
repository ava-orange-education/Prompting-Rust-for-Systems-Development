fn parse_object(chars: &mut std::iter::Peekable<std::str::Chars>) -> Result<JsonValue, String> {
    chars.next(); // consume '{'
    let mut obj = HashMap::with_capacity(8); // estimate typical object size
    skip_whitespace(chars);
    // ... rest of implementation
}

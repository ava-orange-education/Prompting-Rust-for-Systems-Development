fn parse_string(chars: &mut std::iter::Peekable<std::str::Chars>) -> Result<JsonValue, String> {
    chars.next(); // consume opening quote
    let mut s = String::with_capacity(64); // estimate typical string length
    // ... rest of implementation
}

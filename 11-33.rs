use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub enum JsonValue {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<JsonValue>),
    Object(HashMap<String, JsonValue>),
}

pub fn parse(input: &str) -> Result<JsonValue, String> {
    let mut chars = input.chars().peekable();
    parse_value(&mut chars)
}

fn parse_value(chars: &mut std::iter::Peekable<std::str::Chars>) -> Result<JsonValue, String> {
    skip_whitespace(chars);
    match chars.peek() {
        Some('"') => parse_string(chars),
        Some('t') | Some('f') => parse_bool(chars),
        Some('n') => parse_null(chars),
        Some('[') => parse_array(chars),
        Some('{') => parse_object(chars),
        Some(c) if c.is_numeric() || *c == '-' => parse_number(chars),
        _ => Err("Unexpected character".to_string()),
    }
}

fn parse_string(chars: &mut std::iter::Peekable<std::str::Chars>) -> Result<JsonValue, String> {
    chars.next(); // consume opening quote
    let mut s = String::new();
    loop {
        match chars.next() {
            Some('"') => return Ok(JsonValue::String(s)),
            Some('\\') => {
                match chars.next() {
                    Some('n') => s.push('\n'),
                    Some('t') => s.push('\t'),
                    Some(c) => s.push(c),
                    None => return Err("Unterminated escape".to_string()),
                }
            }
            Some(c) => s.push(c),
            None => return Err("Unterminated string".to_string()),
        }
    }
}

fn parse_number(chars: &mut std::iter::Peekable<std::str::Chars>) -> Result<JsonValue, String> {
    let mut num_str = String::new();
    while let Some(&c) = chars.peek() {
        if c.is_numeric() || c == '.' || c == '-' || c == 'e' || c == 'E' || c == '+' {
            num_str.push(c);
            chars.next();
        } else {
            break;
        }
    }
    num_str.parse::<f64>()
        .map(JsonValue::Number)
        .map_err(|_| "Invalid number".to_string())
}

// Similar implementations for parse_bool, parse_null, parse_array, parse_object
// and skip_whitespace...

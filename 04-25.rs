fn collect_tokens(input: &str) -> Vec<&str> {
    TokenParser::new(input).collect()
}

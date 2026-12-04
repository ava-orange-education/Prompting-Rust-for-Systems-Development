fn collect_tokens<'a>(parser: &'a mut Parser) -> Vec<&'a str> {
    let mut tokens = Vec::new();
    while let Some(token) = parser.next_token() {
        tokens.push(token);
    }
    tokens
}

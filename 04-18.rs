fn collect_tokens(input: String) -> Vec<&str> {
    let mut parser = Parser::new(input);
    let mut tokens = Vec::new();

    while let Some(token) = parser.next_token() {
        tokens.push(token);
    }

    tokens
}

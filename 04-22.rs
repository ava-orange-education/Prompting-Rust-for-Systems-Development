struct TokenIterator<'a> {
    parser: &'a mut Parser,
}

impl<'a> Iterator for TokenIterator<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<Self::Item> {
        self.parser.next_token()
    }
}

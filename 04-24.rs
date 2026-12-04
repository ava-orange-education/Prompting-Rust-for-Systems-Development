struct TokenParser<'a> {
    input: &'a str,
    position: usize,
}

impl<'a> TokenParser<'a> {
    fn new(input: &'a str) -> Self {
        TokenParser { input, position: 0 }
    }

    fn next_token(&mut self) -> Option<&'a str> {
        if self.position >= self.input.len() {
            return None;
        }

        let start = self.position;
        while self.position < self.input.len() && !self.input[self.position..].chars().next().unwrap().is_whitespace() {
            self.position += 1;
        }

        Some(&self.input[start..self.position])
    }
}

impl<'a> Iterator for TokenParser<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<Self::Item> {
        self.next_token()
    }
}

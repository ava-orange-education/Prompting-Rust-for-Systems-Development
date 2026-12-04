struct TokenParser<'a> {
    input: &'a str,
    position: usize,
}

impl<'a> TokenParser<'a> {
    fn new(input: &'a str) -> Self {
        TokenParser { input, position: 0 }
    }

    fn next_token(&mut self) -> Option<&'a str> {
        // Skip leading whitespace
        while self.position < self.input.len() {
            if !self.input[self.position..].chars().next().unwrap().is_whitespace() {
                break;
            }
            self.position += self.input[self.position..].chars().next().unwrap().len_utf8();
        }

        if self.position >= self.input.len() {
            return None;
        }

        let start = self.position;
        while self.position < self.input.len() {
            let c = self.input[self.position..].chars().next().unwrap();
            if c.is_whitespace() {
                break;
            }
            self.position += c.len_utf8();
        }

        if start < self.position {
            Some(&self.input[start..self.position])
        } else {
            None
        }
    }
}

impl<'a> Iterator for TokenParser<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<Self::Item> {
        self.next_token()
    }
}

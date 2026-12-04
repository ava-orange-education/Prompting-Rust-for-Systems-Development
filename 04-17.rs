struct Parser {
    input: String,
    position: usize,
}

impl Parser {
    fn new(input: String) -> Self {
        Parser { input, position: 0 }
    }

    fn next_token(&mut self) -> Option<&str> {
        if self.position >= self.input.len() {
            return None;
        }

        let start = self.position;
        while self.position < self.input.len() && !self.input.chars().nth(self.position).unwrap().is_whitespace() {
            self.position += 1;
        }

        Some(&self.input[start..self.position])
    }
}

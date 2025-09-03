use crate::tokens::Tokens;

pub struct Parser {
    tokens: Vec<Tokens>,
    current: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Tokens>) -> Self {
        Parser { tokens, current: 0 }
    }

    pub fn peek(&self) -> &Tokens {
        self.tokens.get(self.current).unwrap()
    }

    pub fn next(&mut self) -> &Tokens {
        let token = self.tokens.get(self.current).unwrap();
        self.current += 1;
        token
    }

    pub fn expect(&self, expectation: &Tokens) -> Result<(), ()> {
        if self.peek() != expectation {
            Err(())
        } else {
            Ok(())
        }
    }
}


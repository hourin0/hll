use crate::{expr::{Expr}, tokens::Tokens};

pub struct Parser {
    tokens: Vec<Tokens>,
    current: usize,
}

#[allow(dead_code)]
impl Parser {
    pub fn new(tokens: Vec<Tokens>) -> Self {
        Parser { tokens, current: 0 }
    }

    pub fn peek(&self) -> Option<&Tokens> {
        self.tokens.get(self.current)
    }

    pub fn next(&mut self) -> Option<&Tokens> {
        let token = self.tokens.get(self.current);
        self.current += 1;
        token
    }

    pub fn expect(&self, expectation: &Tokens) -> Result<(), ()> {
        if self.peek().unwrap() != expectation {
            Err(())
        } else {
            Ok(())
        }
    }

    pub fn parse(&mut self) -> Result<Expr, &'static str> {
        let mut root = Expr::default();

        while let Some(token) = self.next() {
            match token {
                _ => continue,
            }
        }

        Ok(root)
    }
}


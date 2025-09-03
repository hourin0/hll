use logos::Logos;

#[derive(Logos, Debug, PartialEq)]
#[logos(skip r"[ \t\n\f]+")]
pub enum Tokens {
    #[regex("[a-zA-Z_][0-9a-zA-Z_]*")] Identifier,
}


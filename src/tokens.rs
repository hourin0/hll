use logos::Logos;

#[derive(Logos, Debug, PartialEq)]
#[logos(skip r"[ \t\n\f]+")]
pub enum Tokens {
    #[regex(r"-?[0-9]\.?[0-9]*", |x| x.slice().parse::<f32>().unwrap())]
    Number(f32),

    #[regex("[a-zA-Z_][0-9a-zA-Z_]*", |x| x.slice().to_owned())]
    Identifier(String),
}


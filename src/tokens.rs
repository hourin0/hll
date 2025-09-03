use logos::Logos;

#[derive(Logos, Debug, PartialEq)]
#[logos(skip r"[ \t\n\f]+")]
pub enum Tokens {
    #[regex("//.*")]
    Comment,

    #[regex("#.*")]
    Macro,

    #[token("true", |_| true)]
    #[token("false", |_| false)]
    Bool(bool),

    #[regex(r"-?[0-9]\.?[0-9]*", |x| x.slice().parse::<f32>().unwrap())]
    Number(f32),

    #[regex("\"[^\"]*\"", |x| x.slice().to_owned())]
    StringLiteral(String),

    #[token(";")] Semicolon,

    #[token("local")]
    Local,

    #[token("=")] Assign,
    #[token("+")] Add,
    #[token("-")] Minus,
    #[token("/")] Div,
    #[token("*")] Mul,

    #[token("print")]
    Print,

    #[token("(")] ParenOpen,
    #[token(")")] ParenClose,

    #[regex("[a-zA-Z_][0-9a-zA-Z_]*", |x| x.slice().to_owned())]
    Identifier(String),
}


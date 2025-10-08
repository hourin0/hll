use logos::Logos;

#[derive(Logos, Debug, PartialEq)]
#[logos(skip r"[ \t\n\f]+")]
pub enum Tokens {
    #[regex("//.*")]
    Comment,

    #[regex(r"%[^\s%]*", |x| {
        let mut file = x.slice().to_owned();
        file.remove(0);
        file
    })]
    Include(String),

    #[regex(r"#[^\s#]*", |x| {
        let mut tagstr = x.slice().to_owned();
        tagstr.remove(0);
        tagstr
    })]
    Tag(String),

    #[token("true", |_| true)]
    #[token("false", |_| false)]
    Bool(bool),

    #[token("nil")]
    #[token("Nil")]
    Nil,

    #[regex(r"-?[0-9]+\.?[0-9]*", |x| x.slice().parse::<f32>().unwrap())]
    Number(f32),

    #[regex("\"[^\"]*\"", |x| {
        let mut strl = x.slice().to_owned();
        strl.pop();
        strl.remove(0);
        strl
    })]
    StringLiteral(String),

    #[token("lst::get")] ListGet,
    #[token("lst::asn")] ListAsn,
    #[token("lst::len")] ListLen,
    #[token("lst::push")] ListPush,

    #[token("if")] If,
    #[token("loop")] Loop,

    #[token("decl")] Declare,
    #[token("asn")] Assign,
    #[token("drop")] Drop,

    #[token("{")] BlockOpen,
    #[token("}")] BlockClose,

    #[token(";")] Semicolon,

    #[token("(")] ParenOpen,
    #[token(")")] ParenClose,

    #[regex(r"[a-zA-Z_][0-9a-zA-Z_:\-\+]*", |x| x.slice().to_owned())]
    Identifier(String),
}


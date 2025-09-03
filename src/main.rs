use logos::Logos;

mod expr;
mod parser;
mod tokens;

fn main() {
    let src = r#"
        local x = 5.147598;
        print("hello world");
    "#;

    let mut lexer = tokens::Tokens::lexer(src);

    while let Some(token) = lexer.next() {
        println!("{:?}", token);
    }
}

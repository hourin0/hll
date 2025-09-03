use logos::Logos;

mod tokens;

fn main() {
    let src = r#"
        let x = 5;
    "#;

    let mut lexer = tokens::Tokens::lexer(src);

    while let Some(token) = lexer.next() {
        println!("{:?} -> {:?}", token, lexer.slice());
    }
}

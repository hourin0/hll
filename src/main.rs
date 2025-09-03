use logos::Logos;

mod expr;
mod parser;
mod tokens;

fn main() {
    let src = r#"
    {
        print("Hello World");
        print(add(34.3 div(8 4)));
    }
    "#;

    let ops: Vec<_> = tokens::Tokens::lexer(src)
        .collect::<Result<_, _>>()
        .unwrap();

    /*
    for token in &ops {
        println!("{:?}", token);
    }
    */

    let mut parser = parser::Parser::new(ops);
    let expr = match parser.parse() {
        Ok(expr) => expr,
        Err(what) => {
            eprintln!("{}", what);
            panic!()
        }
    };

    /*
    println!("AST:");
    println!("{:?}", expr);
    */

    expr.eval();
}


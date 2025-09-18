use std::io::{self, Read};

use logos::Logos;

mod builtin;
mod expr;
mod parser;
mod runtime;
mod tokens;

mod dc_elim;

fn main() {
    let mut src = Vec::new();
    let stdin = io::stdin();
    let mut handle = stdin.lock();
    handle.read_to_end(&mut src)
        .expect("Failed to read from STDIN");

    let src = String::from_utf8(src)
        .expect("Failed to convert STDIN to valid UTF8");

    let ops: Vec<_> = tokens::Tokens::lexer(&src)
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

    let mut rt = runtime::RuntimeDict::new();
    expr.eval(&mut rt);
}


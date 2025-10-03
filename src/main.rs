use std::{io::{self, Read}, time::Instant};

use logos::Logos;

use crate::expr::Expr;

mod builtin;
mod error;
mod evaluate;
mod expr;
mod parser;
mod runtime;
mod tags;
mod tokens;
mod tree;

mod dc_elim;

fn main() {
    let mut src = Vec::new();
    let stdin = io::stdin();
    let mut handle = stdin.lock();
    handle.read_to_end(&mut src)
        .expect("Failed to read from STDIN");

    let src = String::from_utf8(src)
        .expect("Failed to convert STDIN to valid UTF8");

    let before = Instant::now();

    let ops: Vec<_> = tokens::Tokens::lexer(&src)
        .collect::<Result<_, _>>()
        .unwrap();

    /*
    for token in &ops {
        println!("{:?}", token);
    }
    */

    let mut parser = parser::Parser::new(ops);
    let exprs = match parser.parse_top_level() {
        Ok(exprs) => exprs,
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
    let mut finexpr = Expr::Nil;
    for expr in exprs {
        finexpr = expr.eval(&mut rt);
    }

    println!("{} in {}ms",
        finexpr,
        before.elapsed().as_micros());
}


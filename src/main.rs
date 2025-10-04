use std::{fs, io::{self, Read}, time::Instant};

use clap::Parser;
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

#[derive(clap::Parser)]
struct Arguments {
    file: Option<String>,
    // TODO: add options for benchmarking and stuff
}

fn get_src(args: &Arguments) -> String {
    match args.file.as_deref() {
        None | Some("--") => {
            let mut src = Vec::new();

            let stdin = io::stdin();
            let mut handle = stdin.lock();
            handle.read_to_end(&mut src)
                .expect("Failed to read from STDIN");

            String::from_utf8(src)
                .expect("Failed to convert STDIN to valid UTF8")
        }

        Some(file) => {
            fs::exists(file).expect("file not found");
            fs::read_to_string(file).unwrap()
        }
    }
}

fn main() {
    let args = Arguments::parse();
    let src = get_src(&args);

    let before = Instant::now();

    let ops: Vec<_> = tokens::Tokens::lexer(&src)
        .collect::<Result<_, _>>()
        .unwrap();

    let mut parser = parser::Parser::new(ops);
    let exprs = match parser.parse_top_level() {
        Ok(exprs) => exprs,
        Err(what) => {
            eprintln!("{}", what);
            panic!()
        }
    };

    let mut rt = runtime::RuntimeDict::new();
    let mut finexpr = Expr::Nil;
    for expr in exprs {
        finexpr = expr.eval(&mut rt);
    }

    println!("{} in {}ms",
        finexpr,
        before.elapsed().as_micros());
}


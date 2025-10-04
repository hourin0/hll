use std::{fs, io::{self, Read}, process::ExitCode, time::Instant};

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
    /// HLL source code file. Leave empty or use '--' to
    /// read from STDIN.
    file: Option<String>,

    /// Value expected at program's end.
    #[arg(short = 'e', long = "expect")]
    expect: Option<f32>,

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

fn check_expectation(expr: &Expr, args: &Arguments) -> bool {
    if let Some(num) = args.expect {
        match expr {
            Expr::Number(x) => *x == num,
            _ => false,
        }
    } else {
        true
    }
}

fn main() -> ExitCode {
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

    eprintln!("{} in {}ms",
        finexpr,
        before.elapsed().as_micros());

    if check_expectation(&finexpr, &args) {
        ExitCode::SUCCESS
    } else {
        eprintln!("Failure: expected {}", args.expect.unwrap());
        ExitCode::FAILURE
    }
}


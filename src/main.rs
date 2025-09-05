use logos::Logos;

mod expr;
mod parser;
mod runtime;
mod tokens;

fn main() {
    let src = r#"
    {
        // Note: semicolons aren't necessary.
        decl(message "i love metal gear solid");
        decl(x 5);
        decl(y 6);
        decl(main {
            print(add(x y));
            print("gugugaga");
            print(message);
        });

        main();
        loop(x {
            if(mod(x 2)
                print(x " is odd")
                print(x " is even")
            );
            asn(x sub(x 1));
        })

        loop(true print("test"));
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

    let mut rt = runtime::RuntimeDict::default();
    expr.eval(&mut rt);
}


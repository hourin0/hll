use logos::Logos;

mod builtin;
mod expr;
mod parser;
mod runtime;
mod tokens;

mod dc_elim;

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

        decl(test {print(r0)});
        test(1);

        main();
        loop(x {
            if(mod(x 2)
                print(x " is odd")
                print(x " is even")
            );
            asn(x sub(x 1));
        })

        print("fizzbuzz program");

        decl(i 1);

        loop(not(eq(i 16)) {
            if(not(mod(i 15)) print("fizzbuzz")
                if(not(mod(i 3)) print("fizz")
                    if(not(mod(i 5)) print("buzz")
                        print(i)
                    )
                )
            );

            asn(i add(i 1));
        });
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

    let mut rt = runtime::RuntimeDict::new();
    expr.eval(&mut rt);
}


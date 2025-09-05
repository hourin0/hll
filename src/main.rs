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
        asn(x 0);
        if(y print("hehe"));
        if(
            x
            print("x yes")
            {
                print("x no");
                if(y print("y yes") print("y no"));
            }
        );
        print(main);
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


# The hll programming language
## Installation
Just do it like normal Rust crates. Change directory to the repository and do
```
cargo install --path .
```

## Usage
The hll interpreter by default reads from STDIN, parses then executes one
single statement/expression, and exits.

For reading a source code file:
```
cat source.hll | hll
```

In case you haven't installed hll yet:
```
cat source.hll | cargo run
```

## Features
### Minimal syntax
hll code contains expressions and blocks. Everything are treated as function
calls. This makes memorizing syntax and implementing the language easier.

Branching, loop, and binding (we don't use variable here) declaration or
assigning new value to a binding all have syntax similar to a function call.

```
{
    decl(main {
        println("Hello World")
    })

    main()
}
```

### Dynamic type and function-first
A binding holds an expression, and that's it. After declaring a binding, you
can overwrite it with another expression of any type.

Because code blocks are also treated as an expression, you can also declare
functions this way. And you can also pass functions this way too.

Check `test/fp.hll` for example of passing a function as parameter.

```
{
    decl(x 1);
    println(x); // prints 1

    asn(x "meow");
    println(x); // prints "meow"
}
```

### Blocks
Block contains a list of expressions, no matter what type they are. This allows
the programmer to also use blocks like arrays. In fact, a function is just an
array of expressions.

The programmer can use `lst::get()` and `lst::asn()` to access and modify any
block. Including code blocks of a function.

### Built-in functions
- `decl(x exp)`: declare a binding.
- `asn(x exp)`: assign new expression to an already declared binding.
- `if(condition if-true else)`: branching. The `else` is optional.
- `loop(condition do)`: loop.
- `lst::get(list index)`: retrieve an expression from a block.
- `lst::asn(list index new-expr)`: replaces an expression from a block with a
  new one (not yet implemented).

There are more built-in functions for arithmetics and logic operations. You can
check the examples in `test/`.

## Why
fun and torture


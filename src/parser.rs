use std::vec;

use logos::Logos;

use crate::{expr::*, tags::TagTokens, tokens::Tokens};

pub struct Parser {
    tokens: Vec<Tokens>,
    current: usize,
}

#[allow(dead_code)]
impl Parser {
    pub fn new(tokens: Vec<Tokens>) -> Self {
        Parser { tokens, current: 0 }
    }

    pub fn peek(&self) -> Option<&Tokens> {
        self.tokens.get(self.current)
    }

    pub fn next(&mut self) -> Option<&Tokens> {
        let token = self.tokens.get(self.current);
        self.current += 1;
        token
    }

    pub fn expect(&self, expectation: &Tokens) -> Result<(), ()> {
        if self.peek().unwrap() != expectation {
            Err(())
        } else {
            Ok(())
        }
    }

    fn parse_listop(&mut self) -> Result<Box<ListOp>, &'static str> {
        self.expect(&Tokens::ParenOpen).unwrap();
        self.next();

        let name = match self.next() {
            Some(Tokens::Identifier(id)) => id.to_owned(),
            _ => return Err("expected identifier")
        };

        let index = match self.peek() {
            Some(Tokens::ParenClose) => Expr::Nil,
            _ => self.parse_strip().unwrap()
        };

        let new_value: Option<Expr> = match self.peek() {
            Some(Tokens::ParenClose) => None,
            _ => Some(self.parse_strip().unwrap())
        };

        self.expect(&Tokens::ParenClose).unwrap();
        self.next();

        Ok(Box::new(ListOp {
            list: name,
            index,
            new_value
        }))
    }

    fn parse_declaration(&mut self) -> Result<Box<Declaration>, &'static str> {
        self.next();

        let name = match self.next() {
            Some(Tokens::Identifier(id)) => id.to_owned(),
            _ => return Err("expected identifier")
        };

        let expr = self.parse_strip().unwrap();

        match self.next() {
            Some(Tokens::ParenClose) =>
                Ok(Box::new(Declaration{name, expr})),
            _ => Err("expected closing paren")
        }
    }

    fn parse_if(&mut self) -> Result<Expr, &'static str> {
        // Eats the opening paren
        self.next();

        let cond = self.parse_strip().unwrap();
        let if_true = self.parse_strip().unwrap();

        let otherwise: Option<Expr> = match self.peek() {
            Some(Tokens::ParenClose) => None,
            _ => Some(self.parse_strip().unwrap())
        };

        // Eats the closing paren
        self.next();

        Ok(Expr::If(Box::new(
            IfClause{cond, if_true, otherwise}
        )))
    }

    fn parse_call(&mut self, name: &str) -> Result<Expr, &'static str> {
        self.next();
        let mut args: Vec<Expr> = vec![];

        while let Some(token) = self.peek() {
            match token {
                Tokens::ParenClose => {
                    self.next();
                    break;
                }

                _ => {
                    let arg = self.parse_strip().unwrap();
                    args.push(arg);
                }
            }
        }

        Ok(Expr::Call(Box::new(FnCall {
            callee: Expr::Identifier(name.to_owned()),
            args
        })))
    }

    fn parse_block(&mut self) -> Result<Expr, &'static str> {
        let mut exprs: Vec<Expr> = vec![];

        while let Some(token) = self.peek() {
            match token {
                Tokens::Semicolon => {
                    self.next();
                    continue;
                }

                Tokens::BlockClose => {
                    self.next();
                    break;
                },

                _ => {
                    let expr = self.parse_strip().unwrap();
                    exprs.push(expr);
                }
            }
        }

        Ok(Expr::Block(
            Box::new(
                Block{exprs}
            )
        ))
    }

    fn parse_tag(tag: &str) -> Result<Option<TagTokens>, &'static str> {
        let lexer = TagTokens::lexer(tag);
        let parsed_tags: Vec<_> = match lexer.collect::<Result<_, _>>() {
            Ok(x) => x,
            Err(_) => return Err("error parsing tag"),
        };

        if let Some(tag) = parsed_tags.first() {
            Ok(Some(tag.to_owned()))
        } else {
            Ok(None)
        }
    }

    fn parse_tags(&mut self) -> Result<Vec<TagTokens>, &'static str> {
        let mut tags: Vec<TagTokens> = Vec::new();

        loop {
            match self.peek() {
                Some(Tokens::Tag(tagstr)) => {
                    let parsed = Self::parse_tag(tagstr)?;
                    if let Some(tag) = parsed {
                        tags.extend(tag.implications());
                    }
                }

                _ => break,
            }

            self.next();
        }

        Ok(tags)
    }

    fn parse_primary(&mut self) -> Result<Expr, &'static str> {
        match self.next() {
            Some(Tokens::Comment) => Ok(Expr::Nil),

            Some(Tokens::Include(file)) => Ok(Expr::IncludeSrc(
                IncludeSrc {
                    file: file.to_owned()
                })),

            Some(Tokens::Tag(_)) => Err("tags not allowed in primary exprs"),

            Some(Tokens::Bool(b)) => Ok(Expr::Boolean(*b)),

            Some(Tokens::Nil) => Ok(Expr::Nil),

            Some(Tokens::StringLiteral(string)) =>
                Ok(Expr::String(string.to_owned())),

            Some(Tokens::Number(num)) =>
                Ok(Expr::Number(*num)),

            Some(Tokens::Semicolon) => Err("unexpected semicolon"),

            Some(Tokens::BlockOpen) => self.parse_block(),

            Some(Tokens::If) => self.parse_if(),

            Some(Tokens::ListGet) =>
                Ok(Expr::ListGet(self.parse_listop().unwrap())),

            Some(Tokens::ListPush) =>
                Ok(Expr::ListPush(self.parse_listop().unwrap())),

            Some(Tokens::ListAsn) =>
                Ok(Expr::ListAsn(self.parse_listop().unwrap())),

            Some(Tokens::ListLen) =>
                Ok(Expr::ListLen(self.parse_listop().unwrap())),

            Some(Tokens::Loop) => {
                self.expect(&Tokens::ParenOpen).unwrap();
                self.next();

                let cond = self.parse_strip()?;
                let body = match self.peek() {
                    Some(Tokens::ParenClose) => {
                        return Err("BU")
                    },

                    _ => self.parse_strip()?
                };

                self.next();

                Ok(Expr::Loop(Box::new(Loop{
                    cond,
                    body
                })))
            },

            Some(Tokens::Drop) => {
                self.expect(&Tokens::ParenOpen).unwrap();
                self.next();
                let mut args: Vec<Expr> = vec![];

                while let Some(token) = self.peek() {
                    match token {
                        Tokens::ParenClose => {
                            self.next();
                            break;
                        }

                        _ => {
                            let arg = self.parse_strip().unwrap();
                            args.push(arg);
                        }
                    }
                }

                Ok(Expr::Drop(Box::new(IdentifierList{
                    ids: args,
                })))
            }

            Some(Tokens::Declare) =>
                Ok(Expr::Decl(self.parse_declaration().unwrap())),

            Some(Tokens::Assign) =>
                Ok(Expr::Assign(self.parse_declaration().unwrap())),

            Some(Tokens::Identifier(what)) => {
                let name = what.clone();
                Ok(Expr::Identifier(name))
            },

            _ => Err("unexpected token in primary expr"),
        }
    }

    pub fn parse_strip(&mut self) -> Result<Expr, &'static str> {
        match self.parse() {
            Ok(tagged_expr) => Ok(tagged_expr.strip()),
            Err(what) => Err(what),
        }
    }

    pub fn parse(&mut self) -> Result<TaggedExpr, &'static str> {
        let tags = self.parse_tags()?;

        /*
        if tags.len() > 0 {
            println!("attached tags {:?}", tags);
        }
        */

        let mut expr = self.parse_primary()?;

        loop {
            match self.peek() {
                Some(Tokens::ParenOpen) => {
                    self.next();
                    let mut args: Vec<Expr> = Vec::new();

                    while let Some(token) = self.peek() {
                        match token {
                            Tokens::ParenClose => {
                                self.next();
                                break;
                            }

                            _ => args.push(self.parse()?.strip()),
                        }
                    }

                    expr = Expr::Call(Box::new(FnCall {
                        callee: expr,
                        args
                    }))
                }

                _ => break,
            }
        }

        Ok(TaggedExpr::attach_tags(expr, tags))
    }

    pub fn parse_top_level(&mut self) -> Result<Vec<TaggedExpr>, &'static str> {
        let mut finexpr: Vec<TaggedExpr> = Vec::new();

        while self.current < self.tokens.len() {
            finexpr.push(self.parse()?);

            if self.peek() == Some(&Tokens::Semicolon) {
                self.next();
            }
        }

        Ok(finexpr)
    }
}


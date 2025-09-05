use std::fmt::Display;

use crate::runtime::RuntimeDict;

#[derive(Debug, Clone)]
pub struct FnCall {
    pub callee: String,
    pub args: Vec<Expr>
}

#[derive(Debug, Clone)]
pub struct Block {
    pub exprs: Vec<Expr>
}

#[derive(Debug, Clone)]
pub struct Declaration {
    pub name: String,
    pub expr: Expr,
}

#[derive(Debug, Default, Clone)]
pub enum Expr {
    #[default]
    None,

    Identifier(String),
    Number(f32),
    String(String),

    Decl(Box<Declaration>),
    Assign(Box<Declaration>),
    Block(Box<Block>),
    Call(Box<FnCall>),
}

impl Display for Expr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Expr::Number(num) => write!(f, "{}", num),
            Expr::String(st) => write!(f, "{}", st),
            _ => write!(f, "{:?}", self),
        }
    }
}

impl Expr {
    pub fn eval(&self, rt: &mut RuntimeDict) -> Expr {
        match self {
            Expr::Block(exprs) => {
                let mut final_result = Expr::default();

                for e in &exprs.exprs {
                    final_result = e.eval(rt)
                }

                final_result
            }

            Expr::Identifier(x) => {
                if let Some(binding) = rt.get(x) {
                    binding.clone().eval(rt)
                } else {
                    panic!("unbound identifier");
                }
            }

            Expr::Decl(what) => {
                rt.set(what.name.to_owned(), what.expr.to_owned());
                Expr::None
            },

            Expr::Assign(what) => {
                if let Some(_) = rt.get(&what.name) {
                    rt.set(what.name.to_owned(), what.expr.to_owned());
                    Expr::None
                } else {
                    panic!("unbound identifier")
                }
            }

            Expr::Call(call) => {
                match call.callee.as_str() {
                    "print" => {
                        for arg in &call.args {
                            println!("{}", arg.eval(rt))
                        }
                        Expr::None
                    },

                    "add" => {
                        let mut total = 0.0;
                        for arg in &call.args {
                            if let Expr::Number(n) = arg.eval(rt) {
                                total += n;
                            } else {
                                panic!("expected number");
                            }
                        }
                        Expr::Number(total)
                    }

                    "sub" => {
                        let mut total = 0.0;
                        for arg in &call.args {
                            if let Expr::Number(n) = arg.eval(rt) {
                                total -= n;
                            } else {
                                panic!("expected number");
                            }
                        }
                        Expr::Number(total)
                    }

                    "mul" => {
                        let mut first = true;
                        let mut total = 0.0;
                        for arg in &call.args {
                            if let Expr::Number(n) = arg.eval(rt) {
                                if first {
                                    total = n;
                                    first = false;
                                } else {
                                    total *= n;
                                }
                            } else {
                                panic!("expected number");
                            }
                        }
                        Expr::Number(total)
                    }

                    "div" => {
                        let mut first = true;
                        let mut total = 0.0;
                        for arg in &call.args {
                            if let Expr::Number(n) = arg.eval(rt) {
                                if first {
                                    total = n;
                                    first = false;
                                } else {
                                    total /= n;
                                }
                            } else {
                                panic!("expected number");
                            }
                        }
                        Expr::Number(total)
                    }

                    s if rt.get(s).is_some() => {
                        // gugugaga
                        rt.get(s).unwrap().clone().eval(rt)
                    }

                    _ => panic!("unknown call {}", call.callee),
                }
            }

            _ => self.clone(),
        }
    }
}


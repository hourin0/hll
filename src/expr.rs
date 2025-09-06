use std::fmt::Display;

use crate::runtime::RuntimeDict;

#[derive(Debug, Clone)]
pub struct FnCall {
    pub callee: String,
    pub args: Vec<Expr>
}

#[derive(Debug, Clone)]
pub struct IdentifierList {
    pub ids: Vec<Expr>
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

#[derive(Debug, Clone)]
pub struct IfClause {
    pub cond: Expr,
    pub if_true: Expr,
    pub otherwise: Option<Expr>,
}

#[derive(Debug, Clone)]
pub struct Loop {
    pub cond: Expr,
    pub body: Expr,
}

#[derive(Debug, Default, Clone)]
pub enum Expr {
    #[default]
    Nil,

    Identifier(String),
    Boolean(bool),
    Number(f32),
    String(String),

    If(Box<IfClause>),
    Loop(Box<Loop>),
    Decl(Box<Declaration>),
    Assign(Box<Declaration>),
    Drop(Box<IdentifierList>),

    Block(Box<Block>),
    Call(Box<FnCall>),
}

impl PartialEq for Expr {
    fn eq(&self, other: &Self) -> bool {
        match self {
            Self::Number(n) => {
                match other {
                    Self::Number(m) => n == m,
                    _ => panic!("cannot compare with different expr type")
                }
            }

            Self::Boolean(n) => {
                match other {
                    Self::Boolean(m) => n == m,
                    _ => panic!("cannot compare with different expr type")
                }
            }

            _ => panic!("can only compare num and bool")
        }
    }
}

impl Display for Expr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Expr::Number(num) => write!(f, "{}", num),
            Expr::String(st) => write!(f, "{}", st),
            Expr::Boolean(b) => write!(f, "{}", b),
            _ => write!(f, "{:?}", self),
        }
    }
}

impl Expr {
    fn eval_to_int(&self, rt: &mut RuntimeDict) -> f32 {
        match self.eval(rt) {
            Expr::Number(num) => num,
            Expr::Boolean(b) => if b { 1.0 } else { 0.0 },
            Expr::Nil => 0.0,
            _ => panic!("cannot convert to number")
        }
    }

    fn eval_to_bool(&self, rt: &mut RuntimeDict) -> bool {
        let g = self.eval(rt);
        let res = match g {
            Expr::Number(n) => n>0.0,
            Expr::Boolean(b) => b,
            Expr::Nil => false,
            _ => panic!("cannot evaluate to true-false"),
        };

        res
    }

    fn eval_declaration_rhs(&self, rt: &mut RuntimeDict)
        -> Expr {
        match self {
            Expr::Block(_) => self.clone(),
            _ => self.eval(rt)
        }
    }

    pub fn eval(&self, rt: &mut RuntimeDict) -> Expr {
        match self {
            Expr::Block(exprs) => {
                let mut final_result = Expr::default();

                for e in &exprs.exprs {
                    final_result = e.eval(rt)
                }

                final_result
            }

            Expr::Drop(what) => {
                for e in &what.ids {
                    match e {
                        Expr::Identifier(id) => rt.drop(id),
                        _ => panic!("can only drop() identifiers"),
                    }
                }

                Expr::Nil
            }

            Expr::Identifier(x) => {
                if let Some(binding) = rt.get(x) {
                    binding.clone().eval(rt)
                } else {
                    panic!("unbound identifier");
                }
            }

            Expr::Loop(l) => {
                let mut last = Expr::Nil;

                while l.cond.eval_to_bool(rt) {
                    last = l.body.eval(rt);
                }

                last
            }

            Expr::If(clause) => {
                let is_true = clause.cond.eval_to_bool(rt);

                if is_true {
                    clause.if_true.eval(rt)
                } else {
                    if let Some(shit) = &clause.otherwise {
                        shit.eval(rt)
                    } else {
                        Expr::Nil
                    }
                }
            }

            Expr::Decl(what) => {
                let val = what.expr.eval_declaration_rhs(rt);
                rt.set(what.name.to_owned(), val);
                Expr::Nil
            },

            Expr::Assign(what) => {
                if let Some(_) = rt.get(&what.name) {
                    let value = what.expr.eval_declaration_rhs(rt);
                    rt.set(what.name.to_owned(), value);
                    Expr::Nil
                } else {
                    panic!("unbound identifier")
                }
            }

            Expr::Call(call) => {
                match call.callee.as_str() {
                    "print" => {
                        for arg in &call.args {
                            print!("{}", arg.eval(rt))
                        }
                        println!();
                        Expr::Nil
                    }

                    "eq" => {
                        let lhs = call.args[0].eval(rt);
                        let rhs = call.args[1].eval(rt);
                        Expr::Boolean(lhs == rhs)
                    }

                    "not" => {
                        let b = call.args[0].eval_to_bool(rt);
                        Expr::Boolean(!b)
                    }

                    "mod" => {
                        let mut first = true;
                        let mut total = 0.0;
                        for arg in &call.args {
                            if let Expr::Number(n) = arg.eval(rt) {
                                if first {
                                    total = n;
                                    first = false;
                                } else {
                                    total %= n;
                                }
                            } else {
                                panic!("expected number");
                            }
                        }
                        Expr::Number(total)
                    }

                    "add" => {
                        let mut total = 0.0;
                        for arg in &call.args {
                            total += arg.eval_to_int(rt)
                        }
                        Expr::Number(total)
                    }

                    "sub" => {
                        let mut first = true;
                        let mut total = 0.0;
                        for arg in &call.args {
                            if let Expr::Number(n) = arg.eval(rt) {
                                if first {
                                    total = n;
                                    first = false;
                                } else {
                                    total -= n;
                                }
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


use std::fmt::Display;

use crate::{builtin::run_builtin_functions, runtime::RuntimeDict};

#[derive(Debug, Clone)]
pub struct FnCall {
    pub callee: Expr,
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

#[derive(Debug, Clone)]
pub struct ListOp {
    pub list: String,
    pub index: Expr,
    pub new_value: Option<Expr>,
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
    ListGet(Box<ListOp>),
    ListAsn(Box<ListOp>),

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
    pub fn eval_to_int(&self, rt: &mut RuntimeDict) -> f32 {
        match self.eval_with_block(rt) {
            Expr::Number(num) => num,
            Expr::Boolean(b) => if b { 1.0 } else { 0.0 },
            Expr::Nil => 0.0,
            _ => panic!("cannot convert to number")
        }
    }

    pub fn eval_to_bool(&self, rt: &mut RuntimeDict) -> bool {
        let g = self.eval_with_block(rt);


        match g {
            Expr::Number(n) => n>0.0,
            Expr::Boolean(b) => b,
            Expr::Nil => false,
            _ => panic!("cannot evaluate to true-false"),
        }
    }

    fn eval_declaration_rhs(&self, rt: &mut RuntimeDict)
        -> Expr {
        match self {
            Expr::Block(_) => self.clone(),
            _ => self.eval(rt)
        }
    }

    pub fn eval_with_block(&self, rt: &mut RuntimeDict) -> Expr {
        if let Expr::Block(block) = self {
            let mut final_result = Expr::default();
            rt.push_scope();

            for e in &block.exprs {
                final_result = e.eval(rt)
            }

            rt.pop_scope();
            final_result
        } else {
            self.eval(rt)
        }
    }

    pub fn eval(&self, rt: &mut RuntimeDict) -> Expr {
        match self {
            Expr::ListGet(lst) => {
                let index = lst.index.eval_to_int(rt) as usize;
                let list = rt.get(&lst.list).unwrap();
                if let Expr::Block(list) = list {
                    list.exprs.get(index).cloned()
                        .ok_or("out of bound")
                        .unwrap()
                } else {
                    panic!("{} not a list", lst.list)
                }
            }

            // TODO: to eval or not to eval
            Expr::ListAsn(lst) => {
                let index = lst.index.eval_to_int(rt) as usize;
                let list = rt.get_mut(&lst.list).unwrap();
                if let Expr::Block(list) = list {
                    if let Some(new_value) = &lst.new_value {
                        list.exprs[index] = new_value.to_owned();
                    }
                    Expr::Nil
                } else {
                    panic!("{} not a list", lst.list)
                }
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
                    binding.clone()
                } else {
                    panic!("unbound identifier {}", x);
                }
            }

            Expr::Loop(l) => {
                let mut last = Expr::Nil;

                while l.cond.eval_to_bool(rt) {
                    last = l.body.eval_with_block(rt);
                }

                last
            }

            Expr::If(clause) => {
                let is_true = clause.cond.eval_to_bool(rt);

                if is_true {
                    clause.if_true.eval_with_block(rt)
                } else if let Some(shit) = &clause.otherwise {
                    shit.eval_with_block(rt)
                } else {
                    Expr::Nil
                }
            }

            Expr::Decl(what) => {
                let val = what.expr.eval_declaration_rhs(rt);
                rt.set(what.name.to_owned(), val);
                Expr::Nil
            },

            Expr::Assign(what) => {
                let value = what.expr.eval_declaration_rhs(rt);
                match rt.assign(what.name.to_owned(), value) {
                    Ok(_) => Expr::Nil,
                    Err(_) => panic!("unbound identifier {}", what.name)
                }
            }

            Expr::Call(call) => {
                if let Some(res) = run_builtin_functions(call, rt) {
                    return res;
                }

                rt.push_scope();
                for counter in 0..call.args.len() {
                    let res = call.args[counter].eval(rt);
                    rt.set(format!("r{counter}"), res);

                    let rc = Expr::Number(call.args.len() as f32);
                    rt.set("rc".to_owned(), rc);
                }

                // TODO: make other stuff callable.
                match &call.callee {
                    Expr::Identifier(iden) => {
                        if let Some(binding) = rt.get(iden) {
                            let res = binding.clone().eval_with_block(rt);
                            rt.pop_scope();
                            res
                        } else {
                            panic!("unknown call {}", call.callee)
                        }
                    }

                    Expr::Block(block) => {
                        Expr::Block(block.clone()).eval_with_block(rt)
                    }

                    Expr::Call(call) => {
                        Expr::Call(call.to_owned())
                            .eval_with_block(rt)
                    }

                    Expr::ListGet(lst) => {
                        Expr::ListGet(lst.to_owned())
                            .eval_with_block(rt)
                    }

                    _ => panic!("{} is not callable", call.callee),
                }

            }

            _ => self.clone(),
        }
    }
}


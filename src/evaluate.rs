use std::fs;
use logos::Logos;

use crate::{
    builtin::run_builtin_functions,
    expr::*,
    parser::Parser, tokens,
    runtime::RuntimeDict
};

impl TaggedExpr {
    pub fn eval(&self, rt: &mut RuntimeDict) -> Expr {
        match &self.expr {
            Expr::Decl(what) => {
                let val = what.expr.eval_declaration_rhs(rt);
                let tags = self.tags().to_owned();
                let tagged = TaggedExpr::attach_tags(val, tags);
                match rt.set(what.name.to_owned(), tagged) {
                    Ok(_) => Expr::Nil,
                    Err(why) => panic!("{} is {}", what.name, why)
                }
            },

            Expr::Assign(what) => {
                let value = what.expr.eval_declaration_rhs(rt);
                match rt.assign(what.name.to_owned(), value) {
                    Ok(_) => Expr::Nil,
                    Err(why) => panic!("{} is {}", what.name, why)
                }
            }

            _ => self.expr.eval(rt),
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

    fn eval_with_block(&self, rt: &mut RuntimeDict) -> Expr {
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
            Expr::IncludeSrc(src) => {
                fs::exists(&src.file).expect("file not found");
                let src = fs::read_to_string(&src.file).unwrap();

                let ops: Vec<_> = tokens::Tokens::lexer(&src)
                    .collect::<Result<_, _>>()
                    .unwrap();

                let mut parser = Parser::new(ops);
                let exprs = match parser.parse_top_level() {
                    Ok(exprs) => exprs,
                    Err(what) => {
                        eprintln!("{}", what);
                        panic!()
                    }
                };

                let mut final_expr = Self::Nil;
                for expr in exprs {
                    final_expr = expr.eval(rt);
                }

                final_expr
            }

            Expr::ListLen(lst) => {
                let list = rt.get(&lst.list).unwrap();
                if let Expr::Block(list) = list {
                    Expr::Number(list.exprs.len() as f32)
                } else if let Expr::String(string) = list {
                    Expr::Number(string.len() as f32)
                } else {
                    panic!("{} not a list", lst.list)
                }
            }

            Expr::ListGet(lst) => {
                let index = lst.index.eval_to_int(rt) as usize;
                let list = rt.get(&lst.list).unwrap();
                if let Expr::Block(list) = list {
                    list.exprs.get(index).cloned()
                        .ok_or("out of bound")
                        .unwrap()
                } else if let Expr::String(string) = list {
                    let char = string.chars().nth(index)
                        .unwrap()
                        .to_string();
                    Expr::String(char)
                } else {
                    panic!("{} not a list", lst.list)
                }
            }

            // TODO: to eval or not to eval
            Expr::ListAsn(lst) => {
                let index = lst.index.eval_to_int(rt) as usize;
                let new_expr = if let Some(v) = &lst.new_value {
                    v.eval(rt)
                } else {
                    Expr::Nil
                };

                let list = rt.get_mut(&lst.list).unwrap();
                if let Expr::Block(list) = list {
                    list.exprs[index] = new_expr.to_owned();
                    Expr::Nil
                } else if let Expr::String(_) = list {
                    todo!("please wait til i implemented chars")
                } else {
                    panic!("{} not a list", lst.list)
                }
            }

            Expr::ListPush(lst) => {
                let index = lst.index.eval_to_int(rt);
                let new_expr = if let Some(v) = &lst.new_value {
                    v.eval(rt)
                } else {
                    Expr::Nil
                };
                let list = rt.get_mut(&lst.list).unwrap();
                if let Expr::Block(list) = list {
                    if index < 0.0 {
                        list.exprs.push(new_expr.clone());
                    } else {
                        todo!("pushing in middle not implemented")
                    }
                    Expr::Nil
                } else {
                    panic!("{} not a list", lst.list)
                }
            }

            Expr::Drop(what) => {
                for e in &what.ids {
                    match e {
                        Expr::Identifier(id) =>
                            match rt.drop(id) {
                                Ok(_) => {},
                                Err(why) => panic!("{} is {}", id, why)
                            }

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
                match rt.set_untagged(what.name.to_owned(), val) {
                    Ok(_) => Expr::Nil,
                    Err(why) => panic!("{} is {}", what.name, why)
                }
            },

            Expr::Assign(what) => {
                let value = what.expr.eval_declaration_rhs(rt);
                match rt.assign(what.name.to_owned(), value) {
                    Ok(_) => Expr::Nil,
                    Err(why) => panic!("{} is {}", what.name, why)
                }
            }

            Expr::Call(call) => {
                if let Some(res) = run_builtin_functions(call, rt) {
                    return res;
                }

                rt.push_scope();
                for counter in 0..call.args.len() {
                    // Ignore the result of set_untagged as there shouldn't
                    // be a tag conflict in the params scope.
                    let res = call.args[counter].eval(rt);
                    let _ = rt.set_untagged(format!("r{counter}"), res);

                    let rc = Expr::Number(call.args.len() as f32);
                    let _ = rt.set_untagged("rc".to_owned(), rc);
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


use crate::{expr::{Expr, FnCall}, runtime::RuntimeDict};

pub fn run_builtin_functions(
    call: &FnCall,
    rt: &mut RuntimeDict) -> Option<Expr> {
    let Expr::Identifier(iden) = &call.callee else {
        return None
    };

    match iden.as_str() {
        "type" => {
            let arg = call.args.first()
                .unwrap_or(&Expr::Nil)
                .eval(rt);

            let num = match arg {
                Expr::Boolean(_) => 3,
                Expr::String(_) => 2,
                Expr::Number(_) => 1,
                Expr::Nil => 0,

                _ => -1,
            };

            Some(Expr::Number(num as f32))
        }

        "print" => {
            for arg in &call.args {
                print!("{}", arg.eval(rt))
            }
            Some(Expr::Nil)
        }

        "println" => {
            for arg in &call.args {
                print!("{}", arg.eval(rt))
            }
            println!();
            Some(Expr::Nil)
        }

        "eq" => {
            let lhs = call.args[0].eval(rt);
            let rhs = call.args[1].eval(rt);
            Some(Expr::Boolean(lhs == rhs))
        }

        "gr" => {
            let lhs = call.args[0].eval_to_int(rt);
            let rhs = call.args[1].eval_to_int(rt);
            Some(Expr::Boolean(lhs > rhs))
        }

        "lt" => {
            let lhs = call.args[0].eval_to_int(rt);
            let rhs = call.args[1].eval_to_int(rt);
            Some(Expr::Boolean(lhs < rhs))
        }

        "and" => {
            let mut res = call.args[0].eval_to_bool(rt);
            for arg in call.args.iter().skip(1) {
                res &= arg.eval_to_bool(rt);
            }
            Some(Expr::Boolean(res))
        }

        "or" => {
            let mut res = false;
            for arg in &call.args {
                res |= arg.eval_to_bool(rt);
            }
            Some(Expr::Boolean(res))
        }

        "not" => {
            let b = call.args[0].eval_to_bool(rt);
            Some(Expr::Boolean(!b))
        }

        "mod" => {
            let mut res = call.args[0].eval_to_int(rt);
            for arg in call.args.iter().skip(1) {
                res %= arg.eval_to_int(rt)
            }
            Some(Expr::Number(res))
        }

        "add" => {
            let mut res = 0.0;
            for arg in &call.args {
                res += arg.eval_to_int(rt)
            }
            Some(Expr::Number(res))
        }

        "sub" => {
            let mut res = call.args[0].eval_to_int(rt);
            for arg in call.args.iter().skip(1) {
                res -= arg.eval_to_int(rt)
            }
            Some(Expr::Number(res))
        }

        "mul" => {
            let mut res = call.args[0].eval_to_int(rt);
            for arg in call.args.iter().skip(1) {
                res *= arg.eval_to_int(rt)
            }
            Some(Expr::Number(res))
        }

        "div" => {
            let mut res = call.args[0].eval_to_int(rt);
            for arg in call.args.iter().skip(1) {
                res /= arg.eval_to_int(rt)
            }
            Some(Expr::Number(res))
        }

        _ => None
    }
}


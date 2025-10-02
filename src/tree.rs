use crate::expr::Expr;

impl Expr {
    pub fn dump_tree(&self, indent: usize) {
        let tab = "  ";
        let pad = tab.repeat(indent);

        match self {
            Expr::Block(block) => {
                println!("{}Block", pad);
                for e in &block.exprs {
                    e.dump_tree(indent + 1)
                }
            }

            Expr::If(clause) => {
                println!("{}If", pad);
                println!("{}Condition:", tab.repeat(indent+1));
                clause.cond.dump_tree(indent+2);

                println!("{}Then:", tab.repeat(indent+1));
                clause.if_true.dump_tree(indent+2);

                if let Some(expr) = &clause.otherwise {
                    println!("{}Then:", tab.repeat(indent+1));
                    expr.dump_tree(indent+2);
                }
            }

            Expr::Loop(clause) => {
                println!("{}Loop", pad);
                println!("{}Condition:", tab.repeat(indent+1));
                clause.cond.dump_tree(indent+2);

                println!("{}Body:", tab.repeat(indent+1));
                clause.body.dump_tree(indent+2);
            }

            Expr::Call(call) => {
                println!("{}{:?}():", pad, call.callee);
                for arg in &call.args {
                    arg.dump_tree(indent + 2);
                }
            }

            _ => println!("{}{:?}", pad, self),
        }
    }
}


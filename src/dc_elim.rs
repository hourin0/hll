use crate::expr::*;

impl Expr {
    pub fn eliminate_dead_code(&self) -> Self {
        match self {
            Expr::If(x) => {
                match x.cond {
                    Expr::Boolean(true) => x.if_true.clone(),
                    Expr::Boolean(false) => {
                        if let Some(b) = &x.otherwise {
                            b.clone()
                        } else {
                            Expr::Nil
                        }
                    }

                    _ => self.clone()
                }
            },

            _ => self.clone()
        }
    }
}


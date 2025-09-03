use std::fmt::Display;

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct FnCall {
    pub callee: String,
    pub args: Vec<Expr>
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct Block {
    pub exprs: Vec<Expr>
}

#[allow(dead_code)]
#[derive(Debug, Default, Clone)]
pub enum Expr {
    #[default]
    None,

    Identifier(String),
    Number(f32),
    String(String),

    Block(Box<Block>),
    Call(Box<FnCall>),
}

impl Display for Expr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Expr::Number(num) => write!(f, "{}", num),
            Expr::String(st) => write!(f, "{}", st),
            Expr::Call(c) => write!(f, "call:{}", &c.callee),
            Expr::Identifier(id) => write!(f, "iden:{}", &id),
            Expr::Block(_) => write!(f, "block"),
            Expr::None => write!(f, "None"),
        }
    }
}

impl Expr {
    pub fn eval(&self) -> Expr {
        match self {
            Expr::Block(exprs) => {
                let mut final_result = Expr::default();

                for e in &exprs.exprs {
                    final_result = e.eval()
                }

                final_result
            }

            Expr::Call(call) => {
                match call.callee.as_str() {
                    "print" => {
                        for arg in &call.args {
                            println!("{}", arg.eval())
                        }
                        Expr::None
                    },

                    "add" => {
                        let mut total = 0.0;
                        for arg in &call.args {
                            if let Expr::Number(n) = arg.eval() {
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
                            if let Expr::Number(n) = arg.eval() {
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
                            if let Expr::Number(n) = arg.eval() {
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
                            if let Expr::Number(n) = arg.eval() {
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

                    _ => panic!("unknown call {}", call.callee),
                }
            }

            _ => self.clone(),
        }
    }
}


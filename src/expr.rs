#[derive(Debug)]
pub struct UnaryOp {
    expr: Expr,
}

#[derive(Debug)]
pub struct BinaryOp {
    lhs: Expr,
    rhs: Expr
}

#[derive(Debug)]
pub enum Expr {
    Number(f32),
    String(String),

    Print(Box<UnaryOp>),

    Add(Box<BinaryOp>),
    Sub(Box<BinaryOp>),
    Mul(Box<BinaryOp>),
    Div(Box<BinaryOp>),
}


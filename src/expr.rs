#[allow(dead_code)]
#[derive(Debug)]
pub struct FnCall {
    pub args: Vec<Expr>
}

#[allow(dead_code)]
#[derive(Debug, Default)]
pub enum Expr {
    #[default]
    None,

    Number(f32),
    String(String),

    Call(Box<FnCall>),
}


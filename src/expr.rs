use std::fmt::Display;

use crate::tags::TagTokens;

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

#[derive(Debug, Clone)]
pub struct IncludeSrc {
    pub file: String,
}

#[derive(Debug, Default, Clone)]
pub enum Expr {
    #[default]
    Nil,

    IncludeSrc(IncludeSrc),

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
    ListLen(Box<ListOp>),
    ListPush(Box<ListOp>),

    Block(Box<Block>),
    Call(Box<FnCall>),
}

impl Expr {
    pub fn same_variant(&self, another: &Expr) -> bool {
        use std::mem;
        mem::discriminant(self) == mem::discriminant(another)
    }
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

            Self::String(n) => {
                match other {
                    Self::String(m) => n == m,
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

pub struct TaggedExpr {
    pub expr: Expr,
    tags: Vec<TagTokens>,
}

impl TaggedExpr {
    pub fn default_tag(expr: Expr) -> Self {
        TaggedExpr { expr, tags: Vec::new() }
    }

    pub fn attach_tags(expr: Expr, tags: Vec<TagTokens>) -> Self {
        TaggedExpr { expr, tags }
    }

    pub fn strip(&self) -> Expr {
        self.expr.clone()
    }

    pub fn tags(&self) -> &Vec<TagTokens> {
        &self.tags
    }
}


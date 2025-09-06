use std::collections::HashMap;

use crate::expr::Expr;

#[derive(Debug, Default)]
pub struct RuntimeDict {
    entries: HashMap<String, Expr>,
}

impl RuntimeDict {
    pub fn get(&self, name: &str) -> Option<&Expr> {
        self.entries.get(name)
    }

    pub fn set(&mut self, name: String, e: Expr) {
        self.entries.insert(name, e);
    }

    pub fn drop(&mut self, name: &str) {
        self.entries.remove(name);
    }
}


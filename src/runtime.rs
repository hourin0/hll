use std::collections::HashMap;

use crate::expr::{Expr, TaggedExpr};

pub struct RuntimeDict {
    entries: Vec<HashMap<String, TaggedExpr>>,
    level: usize,
}

impl RuntimeDict {
    pub fn new() -> Self {
        let mut entries: Vec<HashMap<String, TaggedExpr>> = Vec::new();
        entries.push(HashMap::default());
        RuntimeDict { entries, level: 0 }
    }

    pub fn get(&self, name: &str) -> Option<&Expr> {
        let iter = self.entries
            .iter()
            .rev()
            .take(self.level+1);

        for level in iter {
            if let Some(expr) = level.get(name) {
                return Some(&expr.expr);
            }
        }

        None
    }

    pub fn get_mut(&mut self, name: &str) -> Option<&mut Expr> {
        let iter = self.entries
            .iter_mut()
            .rev()
            .take(self.level+1);

        for level in iter {
            if let Some(expr) = level.get_mut(name) {
                return Some(&mut expr.expr);
            }
        }

        None
    }

    pub fn assign(&mut self, name: String, e: Expr) -> Result<(), ()> {
        for level in (0..=self.level).rev() {
            if self.entries[level].get(&name).is_some() {
                self.entries[level].insert(name, TaggedExpr::default_tag(e));
                return Ok(());
            }
        }

        Err(())
    }

    pub fn set_untagged(&mut self, name: String, e: Expr) {
        self.set(name, TaggedExpr::default_tag(e));
    }

    pub fn set(&mut self, name: String, e: TaggedExpr) {
        self.entries[self.level].insert(name, e);
    }

    pub fn drop(&mut self, name: &str) {
        self.entries[self.level].remove(name);
    }

    pub fn push_scope(&mut self) {
        self.entries.push(HashMap::default());
        self.level += 1;
    }

    pub fn pop_scope(&mut self) {
        self.entries.pop();
        self.level -= 1;
    }
}


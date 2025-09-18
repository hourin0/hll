use std::{collections::HashMap, vec};

use crate::expr::Expr;

#[derive(Debug)]
pub struct RuntimeDict {
    entries: Vec<HashMap<String, Expr>>,
    level: usize,
}

impl RuntimeDict {
    pub fn new() -> Self {
        let mut entries: Vec<HashMap<String, Expr>> = Vec::new();
        entries.push(HashMap::default());
        RuntimeDict { entries, level: 0 }
    }

    pub fn get(&self, name: &str) -> Option<&Expr> {
        for level in (0..=self.level).rev() {
            if let Some(expr) = self.entries[level].get(name) {
                return Some(expr);
            }
        }

        None
    }

    pub fn assign(&mut self, name: String, e: Expr) -> Result<(), ()> {
        for level in (0..=self.level).rev() {
            if self.entries[level].get(&name) != None {
                self.entries[level].insert(name, e);
                return Ok(());
            }
        }

        Err(())
    }

    pub fn set(&mut self, name: String, e: Expr) {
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


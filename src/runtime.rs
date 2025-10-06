use std::collections::HashMap;

use crate::{expr::{Expr, TaggedExpr}, tags::TagTokens};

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

    pub fn assign(&mut self, name: String, e: Expr) -> Result<(), &'static str> {
        for level in (0..=self.level).rev() {
            if let Some(expr) = self.entries[level].get(&name) {
                let tags = expr.tags().to_owned();
                if tags.contains(&TagTokens::Immutable) {
                    return Err("immutable");
                }
                else if tags.contains(&TagTokens::Typed) {
                    if !e.same_variant(&expr.expr) {
                        return Err("typed");
                    }
                }

                let expr = TaggedExpr::attach_tags(e, tags);
                self.entries[level].insert(name, expr);
                return Ok(());
            }
        }

        Err("unbound")
    }

    pub fn set_untagged(&mut self, name: String, e: Expr)
        -> Result<(), &'static str> {
        self.set(name, TaggedExpr::default_tag(e))
    }

    pub fn set(&mut self, name: String, e: TaggedExpr)
        -> Result<(), &'static str> {
        for level in 0..=self.level {
            if let Some(expr) = self.entries[level].get(&name) {
                if expr.tags().contains(&TagTokens::NoShadow) {
                    return Err("no shadow")
                }
            }
        }

        self.entries[self.level].insert(name, e);
        Ok(())
    }

    pub fn drop(&mut self, name: &str) -> Result<(), &'static str> {
        let stack_level = &mut self.entries[self.level];
        if let Some(expr) = stack_level.remove(name) {
            if expr.tags().contains(&TagTokens::NoDrop) {
                stack_level.insert(name.to_owned(), expr);
                Err("no drop")
            } else {
                Ok(())
            }
        } else {
            Err("unbound")
        }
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


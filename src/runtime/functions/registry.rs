use std::collections::HashMap;

use crate::compiler::ast::{FunctionDecl, Program};

pub struct FunctionRegistry<'a> {
    functions: HashMap<&'a str, &'a FunctionDecl>,
}

impl<'a> FunctionRegistry<'a> {
    pub fn new(program: &'a Program) -> Self {
        let mut functions = HashMap::new();
        for function in program.functions() {
            functions.entry(function.name.as_str()).or_insert(function);
        }
        Self { functions }
    }

    pub fn get(&self, name: &str) -> Option<&'a FunctionDecl> {
        self.functions.get(name).copied()
    }
}

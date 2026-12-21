use std::cell::RefCell;
use std::rc::Rc;

use crate::runtime::values::Value;

use super::binding::StoredValue;
use super::scope::Scope;

#[derive(Debug, Clone)]
pub struct GlobalScope {
    scope: Rc<RefCell<Scope>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssignError {
    NotFound,
    Immutable,
}

pub struct Environment {
    current: Rc<RefCell<Scope>>,
    global: Rc<RefCell<Scope>>,
}

impl Environment {
    pub fn new() -> Self {
        let global = Rc::new(RefCell::new(Scope::new(None)));
        Self {
            current: Rc::clone(&global),
            global,
        }
    }

    pub fn global(&self) -> GlobalScope {
        GlobalScope {
            scope: Rc::clone(&self.global),
        }
    }

    pub fn child_of(global: &GlobalScope) -> Self {
        let current = Rc::new(RefCell::new(Scope::new(Some(Rc::clone(&global.scope)))));
        Self {
            current,
            global: Rc::clone(&global.scope),
        }
    }

    pub fn push_scope(&mut self) {
        let child = Rc::new(RefCell::new(Scope::new(Some(Rc::clone(&self.current)))));
        self.current = child;
    }

    pub fn pop_scope(&mut self) {
        let parent = self.current.borrow().parent();
        if let Some(parent) = parent {
            self.current = parent;
        }
    }

    pub fn define(&mut self, name: String, value: Value, mutable: bool) {
        self.current
            .borrow_mut()
            .values_mut()
            .insert(name, StoredValue::new(value, mutable));
    }

    pub fn get(&self, name: &str) -> Option<Value> {
        let mut cursor = Some(Rc::clone(&self.current));
        while let Some(scope) = cursor {
            let (value, parent) = {
                let borrowed = scope.borrow();
                let value = borrowed
                    .values()
                    .get(name)
                    .map(|stored| stored.value.clone());
                (value, borrowed.parent())
            };
            if let Some(value) = value {
                return Some(value);
            }
            cursor = parent;
        }
        None
    }

    pub fn assign(&mut self, name: &str, value: Value) -> Result<(), AssignError> {
        let mut cursor = Some(Rc::clone(&self.current));
        while let Some(scope) = cursor {
            let (result, parent) = {
                let mut borrowed = scope.borrow_mut();
                let parent = borrowed.parent();
                let result = if let Some(stored) = borrowed.values_mut().get_mut(name) {
                    if stored.mutable {
                        stored.value = value.clone();
                        Some(Ok(()))
                    } else {
                        Some(Err(AssignError::Immutable))
                    }
                } else {
                    None
                };
                (result, parent)
            };
            if let Some(result) = result {
                return result;
            }
            cursor = parent;
        }
        Err(AssignError::NotFound)
    }
}

impl Default for Environment {
    fn default() -> Self {
        Self::new()
    }
}

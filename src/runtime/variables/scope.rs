use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use super::binding::StoredValue;

#[derive(Debug, Clone)]
pub struct Scope {
    values: HashMap<String, StoredValue>,
    parent: Option<Rc<RefCell<Scope>>>,
}

impl Scope {
    pub fn new(parent: Option<Rc<RefCell<Scope>>>) -> Self {
        Self {
            values: HashMap::new(),
            parent,
        }
    }

    pub fn values_mut(&mut self) -> &mut HashMap<String, StoredValue> {
        &mut self.values
    }

    pub fn values(&self) -> &HashMap<String, StoredValue> {
        &self.values
    }

    pub fn parent(&self) -> Option<Rc<RefCell<Scope>>> {
        self.parent.clone()
    }
}

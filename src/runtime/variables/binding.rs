use crate::runtime::values::Value;

#[derive(Debug, Clone)]
pub struct StoredValue {
    pub value: Value,
    pub mutable: bool,
}

impl StoredValue {
    pub fn new(value: Value, mutable: bool) -> Self {
        Self { value, mutable }
    }
}

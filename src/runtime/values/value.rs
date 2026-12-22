use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Integer(i64),
    Float(f64),
    Bool(bool),
    String(String),
    Array(Vec<Value>),
    Map(Vec<(String, Value)>),
    Function(String),
    Unit,
}

impl Value {
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Integer(_) => "integer",
            Value::Float(_) => "float",
            Value::Bool(_) => "boolean",
            Value::String(_) => "string",
            Value::Array(_) => "array",
            Value::Map(_) => "map",
            Value::Function(_) => "function",
            Value::Unit => "unit",
        }
    }

    pub fn display_string(&self) -> String {
        match self {
            Value::Integer(value) => value.to_string(),
            Value::Float(value) => value.to_string(),
            Value::Bool(value) => value.to_string(),
            Value::String(value) => value.clone(),
            Value::Array(values) => {
                let items: Vec<String> = values.iter().map(Value::display_string).collect();
                format!("[{}]", items.join(", "))
            }
            Value::Map(entries) => {
                let items: Vec<String> = entries
                    .iter()
                    .map(|(key, value)| match value {
                        Value::String(text) => format!("{:?}: {:?}", key, text),
                        other => format!("{:?}: {}", key, other.display_string()),
                    })
                    .collect();
                format!("{{{}}}", items.join(", "))
            }
            Value::Function(name) => format!("<fn {name}>"),
            Value::Unit => "()".to_string(),
        }
    }

    pub fn equals(&self, other: &Value) -> bool {
        match (self, other) {
            (Value::Integer(left), Value::Integer(right)) => left == right,
            (Value::Float(left), Value::Float(right)) => left == right,
            (Value::Integer(left), Value::Float(right)) => (*left as f64) == *right,
            (Value::Float(left), Value::Integer(right)) => *left == (*right as f64),
            (Value::Bool(left), Value::Bool(right)) => left == right,
            (Value::String(left), Value::String(right)) => left == right,
            (Value::Array(left), Value::Array(right)) => {
                left.len() == right.len() && left.iter().zip(right).all(|(a, b)| a.equals(b))
            }
            (Value::Map(left), Value::Map(right)) => {
                left.len() == right.len()
                    && left.iter().all(|(key, value)| {
                        right
                            .iter()
                            .find(|(other, _)| other == key)
                            .is_some_and(|(_, other)| value.equals(other))
                    })
            }
            (Value::Function(left), Value::Function(right)) => left == right,
            (Value::Unit, Value::Unit) => true,
            _ => false,
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.display_string())
    }
}

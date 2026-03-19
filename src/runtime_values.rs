#[derive(Debug, Clone, PartialEq)]
pub enum RuntimeValue {
    Integer(i32),
    Float(f64),
    Boolean(bool),
    String(String),
    Null,
}

impl RuntimeValue {
    pub fn add(self, other: RuntimeValue) -> RuntimeValue {
        match (self, other) {
            (RuntimeValue::Integer(a), RuntimeValue::Integer(b)) => RuntimeValue::Integer(a + b),
            (RuntimeValue::Float(a), RuntimeValue::Float(b)) => RuntimeValue::Float(a + b),
            (RuntimeValue::String(a), RuntimeValue::String(b)) => {
                RuntimeValue::String(format!("{}{}", a, b))
            }
            _ => panic!("Invalid types for adition"),
        }
    }

    pub fn sub(self, other: RuntimeValue) -> RuntimeValue {
        match (self, other) {
            (RuntimeValue::Integer(a), RuntimeValue::Integer(b)) => RuntimeValue::Integer(a - b),
            (RuntimeValue::Float(a), RuntimeValue::Float(b)) => RuntimeValue::Float(a - b),
            _ => panic!("Invalid types for substraction"),
        }
    }

    pub fn mul(self, other: RuntimeValue) -> RuntimeValue {
        match (self, other) {
            (RuntimeValue::Integer(a), RuntimeValue::Integer(b)) => RuntimeValue::Integer(a * b),
            (RuntimeValue::Float(a), RuntimeValue::Float(b)) => RuntimeValue::Float(a * b),
            _ => panic!("Invalid types for multiplying"),
        }
    }

    pub fn div(self, other: RuntimeValue) -> RuntimeValue {
        match (self, other) {
            (RuntimeValue::Integer(a), RuntimeValue::Integer(b)) => RuntimeValue::Integer(a / b),
            (RuntimeValue::Float(a), RuntimeValue::Float(b)) => RuntimeValue::Float(a / b),
            _ => panic!("Invalid types for division"),
        }
    }
}

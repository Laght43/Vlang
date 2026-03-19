use crate::runtime_values::RuntimeValue;
use crate::types::{Expr, Stmt, Token};
use std::collections::HashMap;

pub struct Environment {
    variables: HashMap<String, RuntimeValue>,
}

impl Environment {
    pub fn new() -> Self {
        Self {
            variables: HashMap::new(),
        }
    }

    pub fn define(&mut self, name: String, value: RuntimeValue) {
        self.variables.insert(name, value);
    }

    pub fn get(&mut self, name: &str) -> RuntimeValue {
        self.variables
            .get(name)
            .cloned()
            .expect(&format!("Undifined variable {}", name))
    }
}

pub struct Interpreter {
    env: Environment,
}

impl Interpreter {
    pub fn new() -> Self {
        Self {
            env: Environment::new(),
        }
    }

    pub fn interpret(&mut self, statements: Vec<Stmt>) {
        for stmt in statements {
            self.execute(stmt);
        }
    }

    fn execute(&mut self, stmt: Stmt) {
        match stmt {
            Stmt::Epression(expr) => {
                self.evaluate(expr);
            }
            Stmt::VarDeclaration { name, value } => {
                let eval_value = self.evaluate(value);
                self.env.define(name, eval_value);
            }
            Stmt::Print(expr) => {
                let value = self.evaluate(expr);
                match value {
                    RuntimeValue::Integer(n) => println!("{}", n),
                    RuntimeValue::Float(n) => println!("{}", n),
                    RuntimeValue::Boolean(b) => println!("{}", b),
                    RuntimeValue::String(s) => println!("{}", s),
                    RuntimeValue::Null => println!("null"),
                }
            }
            Stmt::If {
                condition,
                than_branch,
                else_branch,
            } => {
                let condition_val = self.evaluate(condition);

                let is_truthy = match condition_val {
                    RuntimeValue::Boolean(b) => b,
                    _ => panic!("condition in if must be boolean"),
                };

                if is_truthy {
                    self.execute(*than_branch);
                } else if let Some(else_stmt) = else_branch {
                    self.execute(*else_stmt);
                }
            }
            Stmt::Block(statements) => {
                for s in statements {
                    self.execute(s);
                }
            }
        }
    }

    fn evaluate(&mut self, expr: Expr) -> RuntimeValue {
        match expr {
            Expr::Integer(n) => RuntimeValue::Integer(n),
            Expr::Float(n) => RuntimeValue::Float(n),
            Expr::Boolean(b) => RuntimeValue::Boolean(b),
            Expr::String(s) => RuntimeValue::String(s),
            Expr::Variable(name) => self.env.get(&name),

            Expr::Binary { left, op, right } => {
                let left_val = self.evaluate(*left);
                let right_val = self.evaluate(*right);

                match op {
                    Token::Plus => left_val.add(right_val),
                    Token::Minus => left_val.sub(right_val),
                    Token::Star => left_val.mul(right_val),
                    Token::Slash => left_val.div(right_val),
                    _ => panic!("Unexpected operator"),
                }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Def,
    Print,
    Identifier(String),
    Assign,
    Int(i32),
    Float(f64),
    StringLiteral(String),
    Boolean(bool),
    Plus,
    Minus,
    Star,
    Slash,
    LParen,
    RParen,
    If,
    Else,
    LBrace,
    RBrace,
    EOF,
}

#[derive(Debug, Clone, PartialEq)]
pub enum DataType {
    Int,
    Float,
    Bool,
    String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Integer(i32),
    Float(f64),
    String(String),
    Boolean(bool),
    Variable(String),
    Binary {
        left: Box<Expr>,
        op: Token,
        right: Box<Expr>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    Epression(Expr),
    VarDeclaration {
        name: String,
        value: Expr,
    },
    Print(Expr),
    Block(Vec<Stmt>),
    If {
        condition: Expr,
        than_branch: Box<Stmt>,
        else_branch: Option<Box<Stmt>>,
    },
}

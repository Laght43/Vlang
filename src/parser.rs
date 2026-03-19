use crate::types::{Expr, Stmt, Token};

pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, current: 0 }
    }

    pub fn parse(&mut self) -> Vec<Stmt> {
        let mut statements = Vec::new();
        while !self.is_at_end() {
            statements.push(self.declaration());
        }
        statements
    }

    fn declaration(&mut self) -> Stmt {
        match self.peek() {
            Token::Def => self.var_declaration(),
            Token::Print => self.print_statement(),
            Token::If => self.if_statement(),
            Token::LBrace => Stmt::Block(self.block()),
            _ => Stmt::Epression(self.expression()),
        }
    }

    fn if_statement(&mut self) -> Stmt {
        self.advance();

        let condition = self.expression();

        let than_branch = Box::new(self.declaration());

        let mut else_branch = None;

        if self.peek() == Token::Else {
            self.advance();
            else_branch = Some(Box::new(self.declaration()));
        }

        Stmt::If {
            condition,
            than_branch,
            else_branch,
        }
    }

    fn block(&mut self) -> Vec<Stmt> {
        self.advance();

        let mut statements = Vec::new();

        while !self.is_at_end() && self.peek() != Token::RBrace {
            statements.push(self.declaration());
        }

        if self.advance() != Token::RBrace {
            panic!("Expected '}}' after block");
        }

        statements
    }

    fn var_declaration(&mut self) -> Stmt {
        self.advance();
        let name = if let Token::Identifier(n) = self.advance() {
            n
        } else {
            panic!("Expected Identifier")
        };
        if self.advance() != Token::Assign {
            panic!("Expected '='")
        };
        let value = self.expression();
        Stmt::VarDeclaration { name, value }
    }

    fn print_statement(&mut self) -> Stmt {
        self.advance();

        if self.advance() != Token::LParen {
            panic!("Expected '(' after print");
        }

        let expr = self.expression();

        if self.advance() != Token::RParen {
            panic!("Expected ')' after expression in print");
        }

        Stmt::Print(expr)
    }

    fn expression(&mut self) -> Expr {
        self.equality()
    }

    fn equality(&mut self) -> Expr {
        let mut expr = self.primary();

        while matches!(
            self.peek(),
            Token::Plus | Token::Minus | Token::Star | Token::Slash
        ) {
            let op = self.advance();
            let right = self.primary();
            expr = Expr::Binary {
                left: Box::new(expr),
                op,
                right: Box::new(right),
            };
        }
        expr
    }

    fn primary(&mut self) -> Expr {
        match self.advance() {
            Token::Int(n) => Expr::Integer(n),
            Token::Float(n) => Expr::Float(n),
            Token::Boolean(b) => Expr::Boolean(b),
            Token::StringLiteral(s) => Expr::String(s),
            Token::Identifier(s) => Expr::Variable(s),

            Token::LParen => {
                let expr = self.expression();

                if self.advance() != Token::RParen {
                    panic!("Expected ')' after expresion");
                }

                expr
            }

            token => panic!("Unexpected token: {:?}", token),
        }
    }

    fn advance(&mut self) -> Token {
        if !self.is_at_end() {
            self.current += 1;
        }
        self.previous()
    }

    fn peek(&self) -> Token {
        self.tokens[self.current].clone()
    }

    fn previous(&self) -> Token {
        self.tokens[self.current - 1].clone()
    }

    fn is_at_end(&self) -> bool {
        matches!(self.peek(), Token::EOF)
    }
}

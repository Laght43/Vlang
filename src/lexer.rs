use crate::types::Token;
use std::iter::Peekable;
use std::str::Chars;

pub struct Lexer<'a> {
    input: Peekable<Chars<'a>>,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        Self {
            input: input.chars().peekable(),
        }
    }
    pub fn tokenize(&mut self) -> Vec<Token> {
        let mut tokens = Vec::new();
        while let Some(&ch) = self.input.peek() {
            match ch {
                ' ' | '\n' | '\t' | '\r' => {
                    self.input.next();
                }
                '=' => {
                    self.input.next();
                    tokens.push(Token::Assign);
                }
                '+' => {
                    self.input.next();
                    tokens.push(Token::Plus);
                }
                '-' => {
                    self.input.next();
                    tokens.push(Token::Minus);
                }
                '*' => {
                    self.input.next();
                    tokens.push(Token::Star);
                }
                '/' => {
                    self.input.next();
                    tokens.push(Token::Slash)
                }
                '(' => {
                    self.input.next();
                    tokens.push(Token::LParen);
                }
                ')' => {
                    self.input.next();
                    tokens.push(Token::RParen)
                }
                '{' => {
                    self.input.next();
                    tokens.push(Token::LBrace);
                }
                '}' => {
                    self.input.next();
                    tokens.push(Token::RBrace);
                }
                '"' => tokens.push(self.read_string()),
                '0'..='9' => tokens.push(self.read_number()),
                'a'..='z' | 'A'..='Z' | '_' => tokens.push(self.read_identifier()),
                _ => {
                    self.input.next();
                }
            }
        }
        tokens.push(Token::EOF);
        tokens
    }

    fn read_string(&mut self) -> Token {
        self.input.next();
        let mut s = String::new();
        while let Some(&ch) = self.input.peek() {
            if ch == '"' {
                break;
            }
            s.push(self.input.next().unwrap());
        }
        self.input.next();
        Token::StringLiteral(s)
    }

    fn read_number(&mut self) -> Token {
        let mut s = String::new();
        let mut is_float = false;
        while let Some(&ch) = self.input.peek() {
            if ch.is_digit(10) {
                s.push(self.input.next().unwrap());
            } else if ch == '.' {
                is_float = true;
                s.push(self.input.next().unwrap());
            } else {
                break;
            }
        }
        if is_float {
            Token::Float(s.parse().unwrap_or(0.0))
        } else {
            Token::Int(s.parse().unwrap_or(0))
        }
    }

    fn read_identifier(&mut self) -> Token {
        let mut s = String::new();
        while let Some(&ch) = self.input.peek() {
            if ch.is_alphanumeric() {
                s.push(self.input.next().unwrap());
            } else {
                break;
            }
        }
        match s.as_str() {
            "def" => Token::Def,
            "print" => Token::Print,
            "true" => Token::Boolean(true),
            "false" => Token::Boolean(false),
            "if" => Token::If,
            "else" => Token::Else,
            _ => Token::Identifier(s),
        }
    }
}

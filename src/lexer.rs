use std::iter::Peekable;
use std::str::Chars;

use crate::token::Token;

pub struct Lexer<'a> {
    // Use Peekable to allow looking ahead one character
    input: Peekable<Chars<'a>>,
}

impl<'a> Lexer<'a> {
    // Constructor to create a new Lexer
    pub fn new(input: &'a str) -> Self {
        Lexer {
            input: input.chars().peekable(),
        }
    }

    // Helper to skip over any whitespace characters
    fn skip_whitespace(&mut self) {
        while let Some(&c) = self.input.peek() {
            if c.is_whitespace() {
                self.input.next(); // Consume the whitespace
            } else {
                break;
            }
        }
    }

    // Helper to read a complete identifier or keyword
    fn read_identifier(&mut self, first_char: char) -> String {
        let mut ident = String::new();
        ident.push(first_char);

        // Keep reading characters as long as they are part of an identifier
        while let Some(&c) = self.input.peek() {
            if c.is_alphanumeric() || c == '_' {
                ident.push(self.input.next().unwrap());
            } else {
                break;
            }
        }
        ident
    }

    // Helper to read a complete number
    fn read_number(&mut self, first_char: char) -> i64 {
        let mut number_str = String::new();
        number_str.push(first_char);

        // Keep reading characters as long as they are digits
        while let Some(&c) = self.input.peek() {
            if c.is_digit(10) {
                number_str.push(self.input.next().unwrap());
            } else {
                break;
            }
        }
        number_str.parse::<i64>().unwrap()
    }
}


impl<'a> Iterator for Lexer<'a> {
    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {
        self.skip_whitespace();

        // Look at the next character and decide what token it is
        match self.input.next() {
            // Simple, single-character tokens
            Some('=') => Some(Token::Assign),
            Some(';') => Some(Token::Semicolon),
            Some('(') => Some(Token::LParen),
            Some(')') => Some(Token::RParen),
            Some(',') => Some(Token::Comma),
            Some('+') => Some(Token::Plus),
            Some('{') => Some(Token::LBrace),
            Some('}') => Some(Token::RBrace),

            // Identifiers or numbers
            Some(c) => {
                if c.is_alphabetic() || c == '_' {
                    // It's the start of an identifier or a keyword
                    let literal = self.read_identifier(c);
                    // Check if the identifier is actually a keyword
                    match literal.as_str() {
                        "fn" => Some(Token::Function),
                        "let" => Some(Token::Let),
                        _ => Some(Token::Ident(literal)),
                    }
                } else if c.is_digit(10) {
                    // It's the start of a number
                    Some(Token::Int(self.read_number(c)))
                } else {
                    // We don't recognise this character
                    Some(Token::Illegal)
                }
            }

            // No more characters left, we are at the end
            None => Some(Token::Eof),
        }
    }
}
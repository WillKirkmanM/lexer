#[derive(Debug, PartialEq)]
pub enum Token {
    // Special tokens
    Illegal, // Represents a token we don't recognise
    Eof,     // "End of File," signifies we're done lexing

    // Identifiers and literals
    Ident(String), // e.g., "my_variable", "x", "y"
    Int(i64),      // e.g., 123, 42

    // Operators
    Assign, // =
    Plus,   // +

    // Delimiters
    Comma,     // ,
    Semicolon, // ;
    LParen,    // (
    RParen,    // )
    LBrace,    // {
    RBrace,    // }

    // Keywords
    Function,
    Let,
}
use crate::{lexer::Lexer, token::Token};

pub mod lexer;
pub mod token;

fn main() {
    let input = "
        let five = 5;
        let ten = 10;

        let add = fn(x, y) {
          x + y;
        };

        let result = add(five, ten);
    ";

    println!("Input code:\n{}\n", input);
    println!("--- Tokens ---");

    let lexer = Lexer::new(input);

    // Because Lexer is an iterator, we can use a for loop!
    for token in lexer {
        // Stop when we hit the end of the file
        if token == Token::Eof {
            println!("{:?}", token);
            break;
        }
        println!("{:?}", token);
    }
}
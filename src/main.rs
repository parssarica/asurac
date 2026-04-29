use clap::Parser;

mod cli;
mod compiler;
mod lexer;
mod parser;

#[derive(Debug, Clone, PartialEq)]
pub struct CodePlace {
    pub beginline: usize,
    pub begincol: Option<usize>,
    pub endline: Option<usize>,
    pub endcol: Option<usize>,
}

fn main() {
    let args = cli::Args::parse();
    let file = &args.files[0];
    let content = std::fs::read_to_string(file).unwrap_or_else(|_| {
        println!("ERROR: File '{}' isn't found.", file);
        std::process::exit(1);
    });
    let errors = compiler::compile(&content);

    if errors.is_err() {
        errors.unwrap_err().iter().for_each(|x| match x {
            compiler::CompileError::Lexer(e) => match e.0 {
                lexer::LexerError::InvalidToken => println!(
                    "ERROR: Invalid token found at line {}, column {}.",
                    e.1.beginline,
                    e.1.begincol.unwrap()
                ),
                lexer::LexerError::UnclosedStringLiteral => println!(
                    "ERROR: Unclosed string literal found at line {}, column {}.",
                    e.1.beginline,
                    e.1.begincol.unwrap()
                ),
                lexer::LexerError::InvalidEscape => println!(
                    "ERROR: Invalid escape character found at line {}, column {}.",
                    e.1.beginline,
                    e.1.begincol.unwrap()
                ),
                lexer::LexerError::InvalidHexCode => println!(
                    "ERROR: Invalid hex code found at line {}, column {}.",
                    e.1.beginline,
                    e.1.begincol.unwrap()
                ),
            },
            compiler::CompileError::Parser(e) => match e.0 {
                parser::ParserError::UnexpectedToken => {
                    println!("Unexpected token found at line {}.", e.1.beginline)
                }
                parser::ParserError::NoNumberToken => {
                    println!("No number token found at line {}.", e.1.beginline)
                }
                parser::ParserError::InvalidNullDenotation => {
                    println!("Invalid null denotation found at line {}.", e.1.beginline)
                }
                parser::ParserError::NoToken => {
                    println!("No token found at line {}.", e.1.beginline)
                }
            },
        });
        std::process::exit(1);
    }
}

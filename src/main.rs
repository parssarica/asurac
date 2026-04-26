use clap::Parser;

mod cli;
pub mod lexer;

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
    let tokens = lexer::lexer(&content).unwrap_or_else(|x| {
        match x.0 {
            lexer::LexerError::InvalidToken => println!(
                "ERROR: Invalid token found at line {}, column {}.",
                x.1.beginline,
                x.1.begincol.unwrap()
            ),
            lexer::LexerError::UnclosedStringLiteral => println!(
                "ERROR: Unclosed string literal found at line {}, column {}.",
                x.1.beginline,
                x.1.begincol.unwrap()
            ),
            lexer::LexerError::InvalidEscape => println!(
                "ERROR: Invalid escape character found at line {}, column {}.",
                x.1.beginline,
                x.1.begincol.unwrap()
            ),
            lexer::LexerError::InvalidHexCode => println!(
                "ERROR: Invalid hex code found at line {}, column {}.",
                x.1.beginline,
                x.1.begincol.unwrap()
            ),
        }
        std::process::exit(1);
    });

    tokens.iter().for_each(|t| {
        print!(
            "{} ",
            match t.toktype {
                lexer::TokenType::Ident(ref s) => format!("[IDENT({})]", s),
                lexer::TokenType::Keyword(ref s) => format!("[KEYWORD({})]", s),
                lexer::TokenType::Operator(ref s) => format!("[OPERATOR({})]", s),
                lexer::TokenType::Number(ref s) => format!("[NUMBER({})]", s),
                lexer::TokenType::StrLiteral(ref s) =>
                    format!("[STRING(\"{}\")]", String::from_utf8_lossy(&s)),
                lexer::TokenType::Equal => "[EQUAL]".to_string(),
                lexer::TokenType::Colon => "[COLON]".to_string(),
                lexer::TokenType::Semicolon => "[SEMICOLON]".to_string(),
                lexer::TokenType::LeftParanthesis => "[LEFTPARANTHESIS]".to_string(),
                lexer::TokenType::RightParanthesis => "[RIGHTPARANTHESIS]".to_string(),
                lexer::TokenType::LeftSquareBracket => "[LEFTSQUAREBRACKET]".to_string(),
                lexer::TokenType::RightSquareBracket => "[RIGHTSQUAREBRACKET]".to_string(),
                lexer::TokenType::LeftCurlyBracket => "[LEFTCURLYBRACKET]".to_string(),
                lexer::TokenType::RightCurlyBracket => "[RIGHTCURLYBRACKET]".to_string(),
                lexer::TokenType::Comma => "[COMMA]".to_string(),
            }
        );
    });

    println!();
}

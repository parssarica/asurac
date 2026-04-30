use crate::{lexer, parser, CodePlace};

pub enum CompileError {
    Lexer((lexer::LexerError, CodePlace)),
    Parser((parser::ParserError, CodePlace)),
}

pub fn compile(file: &str) -> Result<(), Vec<CompileError>> {
    let tokens = match lexer::lexer(file) {
        Ok(n) => n,
        Err(x) => return Err(x.into_iter().map(|e| CompileError::Lexer(e)).collect()),
    };

    let _asttrees = match parser::parse(&tokens) {
        Ok(n) => n,
        Err(x) => return Err(x.into_iter().map(|e| CompileError::Parser(e)).collect()),
    };

    Ok(())
}

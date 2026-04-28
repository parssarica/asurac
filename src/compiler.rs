use crate::{lexer, CodePlace};

pub enum CompileError {
    Lexer((lexer::LexerError, CodePlace)),
}

pub fn compile(file: &str) -> Result<(), Vec<CompileError>> {
    let _tokens = match lexer::lexer(file) {
        Ok(n) => n,
        Err(x) => return Err(x.into_iter().map(|e| CompileError::Lexer(e)).collect()),
    };

    Ok(())
}

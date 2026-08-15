use std::fmt;

#[derive(Debug, Copy, Clone, PartialEq, Hash, Eq)]
pub struct CodePlace {
    pub line: usize,
    pub col: usize,
}

impl CodePlace {
    pub fn new(line: usize, col: usize) -> Self {
        Self {
            line: line,
            col: col,
        }
    }
}

impl fmt::Display for CodePlace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.line, self.col)
    }
}

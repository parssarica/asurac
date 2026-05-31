#[derive(Debug, Copy, Clone, PartialEq)]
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

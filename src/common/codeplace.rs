#[derive(Debug, Copy, Clone, PartialEq)]
pub struct CodePlace {
    pub beginline: usize,
    pub begincol: Option<usize>,
    pub endline: Option<usize>,
    pub endcol: Option<usize>,
}

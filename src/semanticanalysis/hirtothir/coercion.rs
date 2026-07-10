use crate::semanticanalysis::hirtothir::hirtothir::{ThirType, ThirTypeKind};

impl<'thir, 'src> ThirType<'thir, 'src> {
    pub fn is_number(&self) -> bool {
        let name = match self.tytype {
            ThirTypeKind::Normal(n) => n,
            _ => return false,
        };

        if name == "char" {
            return true;
        }

        let Some(firstchar) = name.as_bytes().get(0).map(|c| *c as char) else {
            return false;
        };
        if firstchar != 'u' && firstchar != 'i' {
            return false;
        }

        if name.len() <= 1 {
            return false;
        }

        let integer_width = &name.as_bytes()[1..];

        integer_width.iter().all(|c| c.is_ascii_digit())
    }

    pub fn is_slice(&self) -> bool {
        match self.tytype {
            ThirTypeKind::Slice(_) => true,
            _ => false,
        }
    }

    pub fn is_array(&self) -> bool {
        match self.tytype {
            ThirTypeKind::Array { .. } => true,
            _ => false,
        }
    }

    pub fn coerces_with(&self, other: &Self) -> bool {
        (self == other)
            || (self.is_number() && other.is_number())
            || (other.is_slice() && self.is_array())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CodePlace;
    use typed_arena::Arena;

    #[test]
    fn is_number_test1() {
        let arena = Arena::new();
        let ty = arena.alloc(ThirType {
            tytype: ThirTypeKind::Unit,
            pos: CodePlace::new(1, 1),
        });

        assert!(!ty.is_number());
    }

    #[test]
    fn is_number_test2() {
        let arena = Arena::new();
        let ty = arena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("char"),
            pos: CodePlace::new(1, 1),
        });

        assert!(ty.is_number());
    }

    #[test]
    fn is_number_test3() {
        let arena = Arena::new();
        let ty = arena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("type"),
            pos: CodePlace::new(1, 1),
        });

        assert!(!ty.is_number());
    }

    #[test]
    fn is_number_test4() {
        let arena = Arena::new();
        let ty = arena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("u"),
            pos: CodePlace::new(1, 1),
        });

        assert!(!ty.is_number());
    }

    #[test]
    fn is_number_test5() {
        let arena = Arena::new();
        let ty = arena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("uabc"),
            pos: CodePlace::new(1, 1),
        });

        assert!(!ty.is_number());
    }

    #[test]
    fn is_number_test6() {
        let arena = Arena::new();
        let ty = arena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("u64"),
            pos: CodePlace::new(1, 1),
        });

        assert!(ty.is_number());
    }

    #[test]
    fn is_number_test7() {
        let arena = Arena::new();
        let ty = arena.alloc(ThirType {
            tytype: ThirTypeKind::Normal(""),
            pos: CodePlace::new(1, 1),
        });

        assert!(!ty.is_number());
    }

    #[test]
    fn is_slice_test1() {
        let arena = Arena::new();
        let ty = arena.alloc(ThirType {
            tytype: ThirTypeKind::Slice(arena.alloc(ThirType {
                tytype: ThirTypeKind::Normal("u64"),
                pos: CodePlace::new(1, 4),
            })),
            pos: CodePlace::new(1, 1),
        });

        assert!(ty.is_slice());
    }

    #[test]
    fn is_slice_test2() {
        let arena = Arena::new();
        let ty = arena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("u64"),
            pos: CodePlace::new(1, 1),
        });

        assert!(!ty.is_slice());
    }

    #[test]
    fn is_array_test1() {
        let arena = Arena::new();
        let ty = arena.alloc(ThirType {
            tytype: ThirTypeKind::Array {
                size: None,
                arrtype: arena.alloc(ThirType {
                    tytype: ThirTypeKind::Normal("u64"),
                    pos: CodePlace::new(1, 4),
                }),
            },
            pos: CodePlace::new(1, 1),
        });

        assert!(ty.is_array());
    }

    #[test]
    fn is_array_test2() {
        let arena = Arena::new();
        let ty = arena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("u64"),
            pos: CodePlace::new(1, 1),
        });

        assert!(!ty.is_array());
    }

    #[test]
    fn coerces_with_test1() {
        let arena = Arena::new();
        let ty = arena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("u64"),
            pos: CodePlace::new(1, 4),
        });

        assert!(ty.coerces_with(ty));
    }

    #[test]
    fn coerces_with_test2() {
        let arena = Arena::new();
        let ty = arena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("u64"),
            pos: CodePlace::new(1, 4),
        });
        let ty2 = arena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("u32"),
            pos: CodePlace::new(1, 4),
        });

        assert!(ty.coerces_with(ty2));
    }

    #[test]
    fn coerces_with_test3() {
        let arena = Arena::new();
        let ty = arena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("u64"),
            pos: CodePlace::new(1, 4),
        });

        assert!(ty.coerces_with(ty));
    }

    #[test]
    fn coerces_with_test4() {
        let arena = Arena::new();
        let ty = arena.alloc(ThirType {
            tytype: ThirTypeKind::Array {
                size: None,
                arrtype: arena.alloc(ThirType {
                    tytype: ThirTypeKind::Normal("u64"),
                    pos: CodePlace::new(1, 4),
                }),
            },
            pos: CodePlace::new(1, 1),
        });
        let ty2 = arena.alloc(ThirType {
            tytype: ThirTypeKind::Slice(arena.alloc(ThirType {
                tytype: ThirTypeKind::Normal("u64"),
                pos: CodePlace::new(1, 4),
            })),
            pos: CodePlace::new(1, 1),
        });

        assert!(ty.coerces_with(ty2));
    }
}

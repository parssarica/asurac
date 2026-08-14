use crate::semanticanalysis::hirtothir::hirtothir::{ThirType, ThirTypeKind};
use crate::CodePlace;

impl<'thir, 'src> PartialEq for ThirType<'thir, 'src> {
    fn eq(&self, otherty: &Self) -> bool {
        let other = &otherty.tytype;

        match &self.tytype {
            ThirTypeKind::Normal(s) => match other {
                ThirTypeKind::Normal(n) if n == s => true,
                _ => false,
            },
            ThirTypeKind::Generic {
                genericname,
                generictype,
            } => match other {
                ThirTypeKind::Generic {
                    genericname: gn,
                    generictype: gt,
                } if genericname == gn
                    && generictype.iter().enumerate().all(|x| gt[x.0].eq(x.1)) =>
                {
                    true
                }
                _ => false,
            },
            ThirTypeKind::Tuple(tys) => match other {
                ThirTypeKind::Tuple(other_tys)
                    if tys.len() == other_tys.len()
                        && tys.iter().enumerate().all(|x| tys[x.0].eq(x.1)) =>
                {
                    true
                }
                _ => false,
            },
            ThirTypeKind::Array { arrtype, size } => match other {
                ThirTypeKind::Array {
                    arrtype: t,
                    size: s,
                } if arrtype.eq(t) && {
                    match (size, s) {
                        (Some(s1), Some(s2)) => {
                            let s1_evaled = s1.eval();
                            let s2_evaled = s2.eval();

                            match (s1_evaled, s2_evaled) {
                                (Some(n1), Some(n2)) => n1 == n2,
                                _ => false,
                            }
                        }
                        (None, None) => true,
                        _ => false,
                    }
                } =>
                {
                    true
                }
                _ => false,
            },
            ThirTypeKind::Slice(ty) => match other {
                ThirTypeKind::Slice(other_ty) if ty.eq(other_ty) => true,
                _ => false,
            },
            ThirTypeKind::Pointer(ty) => match other {
                ThirTypeKind::Pointer(other_ty) if ty.eq(other_ty) => true,
                _ => false,
            },
            ThirTypeKind::Module { modtype, modfield } => match other {
                ThirTypeKind::Module {
                    modtype: md,
                    modfield: mf,
                } if modfield == mf && modtype.eq(md) => true,
                _ => false,
            },
            ThirTypeKind::Optional(ty) => match other {
                ThirTypeKind::Optional(other_ty) if ty.eq(other_ty) => true,
                _ => false,
            },
            ThirTypeKind::FunctionPointer {
                returntype,
                parameters,
            } => match other {
                ThirTypeKind::FunctionPointer {
                    returntype: r,
                    parameters: p,
                } if returntype.eq(r) && p.iter().enumerate().all(|x| parameters[x.0].eq(x.1)) => {
                    true
                }
                _ => false,
            },
            ThirTypeKind::GenericTypeNum { id, limits: n } => match other {
                ThirTypeKind::GenericTypeNum { id: id2, limits: l }
                    if n.len() == l.len() && n.iter().all(|x| l.contains(x)) && id == id2 =>
                {
                    true
                }
                _ => false,
            },
            ThirTypeKind::Unit => matches!(other, ThirTypeKind::Unit),
            ThirTypeKind::Never => matches!(other, ThirTypeKind::Never),
        }
    }
}

impl<'thir, 'src> ThirType<'thir, 'src> {
    fn prefix_checker(&self, prefixes: &str) -> bool {
        let name = match self.tytype {
            ThirTypeKind::Normal(n) => n,
            _ => return false,
        };

        let Some(firstchar) = name.as_bytes().get(0).map(|c| *c as char) else {
            return false;
        };

        if !prefixes.chars().any(|x| x == firstchar) {
            return false;
        }

        if name.len() <= 1 {
            return false;
        }

        let width = &name.as_bytes()[1..];

        width.iter().all(|c| c.is_ascii_digit())
    }

    pub fn is_number(&self) -> bool {
        let name = match self.tytype {
            ThirTypeKind::Normal(n) => n,
            _ => return false,
        };

        if name == "char" || name == "usize" || name == "isize" {
            return true;
        }

        self.prefix_checker("ui")
    }

    pub fn is_floating_point(&self) -> bool {
        self.prefix_checker("f")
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

    pub fn is_string(&self) -> bool {
        match self.tytype {
            ThirTypeKind::Normal(name) if name == "string" => true,
            _ => false,
        }
    }

    pub fn is_char(&self) -> bool {
        match self.tytype {
            ThirTypeKind::Normal(name) if name == "char" => true,
            _ => false,
        }
    }

    pub fn is_u8(&self) -> bool {
        match self.tytype {
            ThirTypeKind::Normal(name) if name == "u8" => true,
            _ => false,
        }
    }

    pub fn is_slice_type(&self, expectedtype: &str) -> bool {
        match self.tytype {
            ThirTypeKind::Slice(name)
                if name.coerces_with(&ThirType {
                    tytype: ThirTypeKind::Normal(expectedtype),
                    pos: CodePlace::new(1, 1),
                }) =>
            {
                true
            }
            _ => false,
        }
    }

    pub fn is_primitive(&self) -> bool {
        let primitive_types = ["string", "bool", "char"];

        match self.tytype {
            ThirTypeKind::Normal(name)
                if self.is_number()
                    || self.is_floating_point()
                    || primitive_types.contains(&name) =>
            {
                true
            }
            _ => false,
        }
    }

    pub fn is_unit(&self) -> bool {
        self.tytype == ThirTypeKind::Unit
    }

    pub fn coerces_with(&self, other: &Self) -> bool {
        (self.tytype == other.tytype)
            || (self.is_number() && other.is_number())
            || (self.is_number() && other.is_floating_point())
            || (self.is_floating_point() && other.is_number())
            || (other.is_slice() && self.is_array())
            || (other.is_slice() && self.is_string() && (other.is_slice_type("u8")))
            || (other.is_slice()
                && self.is_slice()
                && other.is_slice_type("u8")
                && other.is_slice_type("char"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
    fn is_number_test8() {
        let arena = Arena::new();
        let ty = arena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("usize"),
            pos: CodePlace::new(1, 1),
        });

        assert!(ty.is_number());
    }

    #[test]
    fn is_number_test9() {
        let arena = Arena::new();
        let ty = arena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("isize"),
            pos: CodePlace::new(1, 1),
        });

        assert!(ty.is_number());
    }

    #[test]
    fn is_number_test10() {
        let arena = Arena::new();
        let ty = arena.alloc(ThirType {
            tytype: ThirTypeKind::Unit,
            pos: CodePlace::new(1, 1),
        });

        assert!(!ty.is_floating_point());
    }

    #[test]
    fn is_floating_point_test9() {
        let arena = Arena::new();
        let ty = arena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("f32"),
            pos: CodePlace::new(1, 1),
        });

        assert!(ty.is_floating_point());
    }

    #[test]
    fn is_primitive_test2() {
        let arena = Arena::new();
        let names = ["i32", "f32", "string", "bool", "char"];
        let tys: Vec<&ThirType> = names
            .iter()
            .map(|n| {
                &*arena.alloc(ThirType {
                    tytype: ThirTypeKind::Normal(n),
                    pos: CodePlace::new(1, 1),
                })
            })
            .collect();

        assert!(tys.iter().all(|x| x.is_primitive()));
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
    fn is_string_test1() {
        let arena = Arena::new();
        let ty = arena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("string"),
            pos: CodePlace::new(1, 1),
        });

        assert!(ty.is_string());
        assert!(!ty.is_char());
        assert!(!ty.is_u8());
    }

    #[test]
    fn is_char_test1() {
        let arena = Arena::new();
        let ty = arena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("char"),
            pos: CodePlace::new(1, 1),
        });

        assert!(ty.is_char());
    }

    #[test]
    fn is_u8_test1() {
        let arena = Arena::new();
        let ty = arena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("u8"),
            pos: CodePlace::new(1, 1),
        });

        assert!(ty.is_u8());
    }

    #[test]
    fn is_slice_type_test1() {
        let arena = Arena::new();
        let ty = arena.alloc(ThirType {
            tytype: ThirTypeKind::Slice(arena.alloc(ThirType {
                tytype: ThirTypeKind::Normal("u8"),
                pos: CodePlace::new(1, 1),
            })),
            pos: CodePlace::new(1, 1),
        });

        assert!(!ty.is_slice_type("string"));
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

    #[test]
    fn coerces_with_test5() {
        let arena = Arena::new();
        let ty = arena.alloc(ThirType {
            tytype: ThirTypeKind::Slice(arena.alloc(ThirType {
                tytype: ThirTypeKind::Normal("u8"),
                pos: CodePlace::new(1, 4),
            })),
            pos: CodePlace::new(1, 1),
        });
        let ty2 = arena.alloc(ThirType {
            tytype: ThirTypeKind::Slice(arena.alloc(ThirType {
                tytype: ThirTypeKind::Normal("char"),
                pos: CodePlace::new(1, 4),
            })),
            pos: CodePlace::new(1, 1),
        });

        assert!(ty.coerces_with(ty2));
    }

    #[test]
    fn coerces_with_test7() {
        let arena = Arena::new();
        let ty = arena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("string"),
            pos: CodePlace::new(1, 1),
        });
        let ty2 = arena.alloc(ThirType {
            tytype: ThirTypeKind::Slice(arena.alloc(ThirType {
                tytype: ThirTypeKind::Normal("char"),
                pos: CodePlace::new(1, 1),
            })),
            pos: CodePlace::new(1, 1),
        });

        assert!(ty.coerces_with(ty2));
    }

    #[test]
    fn is_eq_test1() {
        let arena = Arena::new();
        let ty = arena.alloc(ThirType {
            tytype: ThirTypeKind::Generic {
                genericname: "vec",
                generictype: vec![arena.alloc(ThirType {
                    tytype: ThirTypeKind::Normal("string"),
                    pos: CodePlace::new(1, 1),
                })],
            },
            pos: CodePlace::new(1, 1),
        });
        let ty2 = arena.alloc(ThirType {
            tytype: ThirTypeKind::Tuple(vec![arena.alloc(ThirType {
                tytype: ThirTypeKind::Normal("char"),
                pos: CodePlace::new(1, 1),
            })]),
            pos: CodePlace::new(1, 1),
        });

        assert!(ty != ty2);
        assert!(ty2 != ty);
    }

    #[test]
    fn is_eq_test2() {
        let arena = Arena::new();
        let ty = arena.alloc(ThirType {
            tytype: ThirTypeKind::Array {
                size: None,
                arrtype: arena.alloc(ThirType {
                    tytype: ThirTypeKind::Normal("string"),
                    pos: CodePlace::new(1, 1),
                }),
            },
            pos: CodePlace::new(1, 1),
        });
        let ty2 = arena.alloc(ThirType {
            tytype: ThirTypeKind::Slice(arena.alloc(ThirType {
                tytype: ThirTypeKind::Normal("char"),
                pos: CodePlace::new(1, 1),
            })),
            pos: CodePlace::new(1, 1),
        });

        assert!(ty != ty2);
        assert!(ty2 != ty);
    }

    #[test]
    fn is_eq_test3() {
        let arena = Arena::new();
        let ty = arena.alloc(ThirType {
            tytype: ThirTypeKind::Module {
                modtype: arena.alloc(ThirType {
                    tytype: ThirTypeKind::Normal("u64"),
                    pos: CodePlace::new(1, 1),
                }),
                modfield: "abc",
            },
            pos: CodePlace::new(1, 1),
        });
        let ty2 = arena.alloc(ThirType {
            tytype: ThirTypeKind::Module {
                modtype: arena.alloc(ThirType {
                    tytype: ThirTypeKind::Normal("i32"),
                    pos: CodePlace::new(1, 1),
                }),
                modfield: "abc",
            },
            pos: CodePlace::new(1, 1),
        });
        let ty3 = arena.alloc(ThirType {
            tytype: ThirTypeKind::Optional(arena.alloc(ThirType {
                tytype: ThirTypeKind::Normal("i32"),
                pos: CodePlace::new(1, 1),
            })),
            pos: CodePlace::new(1, 1),
        });

        assert!(ty != ty2);
        assert!(ty == ty);
        assert!(ty2 != ty);
        assert!(ty != ty3);
        assert!(ty3 != ty);
    }

    #[test]
    fn is_eq_test4() {
        let arena = Arena::new();
        let ty = arena.alloc(ThirType {
            tytype: ThirTypeKind::FunctionPointer {
                returntype: arena.alloc(ThirType {
                    tytype: ThirTypeKind::Normal("i32"),
                    pos: CodePlace::new(1, 1),
                }),
                parameters: Vec::new(),
            },
            pos: CodePlace::new(1, 1),
        });
        let ty2 = arena.alloc(ThirType {
            tytype: ThirTypeKind::Optional(arena.alloc(ThirType {
                tytype: ThirTypeKind::Normal("i32"),
                pos: CodePlace::new(1, 1),
            })),
            pos: CodePlace::new(1, 1),
        });
        let ty3 = arena.alloc(ThirType {
            tytype: ThirTypeKind::Optional(arena.alloc(ThirType {
                tytype: ThirTypeKind::Normal("u32"),
                pos: CodePlace::new(1, 1),
            })),
            pos: CodePlace::new(1, 1),
        });

        assert!(ty != ty2);
        assert!(ty2 != ty);
        assert!(ty2 != ty3);
        assert!(ty3 != ty2);
    }

    #[test]
    fn is_eq_test5() {
        let arena = Arena::new();
        let ty = arena.alloc(ThirType {
            tytype: ThirTypeKind::Pointer(arena.alloc(ThirType {
                tytype: ThirTypeKind::Normal("i32"),
                pos: CodePlace::new(1, 1),
            })),
            pos: CodePlace::new(1, 1),
        });
        let ty2 = arena.alloc(ThirType {
            tytype: ThirTypeKind::Optional(arena.alloc(ThirType {
                tytype: ThirTypeKind::Normal("i32"),
                pos: CodePlace::new(1, 1),
            })),
            pos: CodePlace::new(1, 1),
        });

        assert!(ty != ty2);
        assert!(ty2 != ty);
        assert!(ty2 == ty2);
    }

    #[test]
    fn is_eq_test6() {
        let arena = Arena::new();
        let ty = arena.alloc(ThirType {
            tytype: ThirTypeKind::Unit,
            pos: CodePlace::new(1, 1),
        });
        let ty2 = arena.alloc(ThirType {
            tytype: ThirTypeKind::Never,
            pos: CodePlace::new(1, 1),
        });

        assert!(ty != ty2);
        assert!(ty2 != ty);
        assert!(ty.is_unit());
    }
}

use std::fmt::Debug;

#[derive(Debug, PartialEq, Clone)]
pub enum Either<T, U>
where
    T: Debug + PartialEq + Clone,
    U: Debug + PartialEq + Clone,
{
    Left(T),
    Right(U),
}

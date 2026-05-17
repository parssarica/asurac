use std::fmt::Debug;

#[derive(Debug, PartialEq)]
pub enum Either<T, U>
where
    T: Debug + PartialEq,
    U: Debug + PartialEq,
{
    Left(T),
    Right(U),
}

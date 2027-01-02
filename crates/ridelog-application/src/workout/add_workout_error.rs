use crate::workout::add_workout_request::InvalidInput;
use crate::workout::RepositoryError;

#[derive(Debug, PartialEq)]
pub enum AddWorkoutError {
    Invalid(Vec<InvalidInput>),
    Storage(RepositoryError),
}

impl From<RepositoryError> for AddWorkoutError {
    fn from(e: RepositoryError) -> Self { Self::Storage(e) }
}
use ridelog_core::Workout;
use uuid::Uuid;

#[derive(Debug, PartialEq)]
pub enum RepositoryError {
    Storage(String),
}

pub trait WorkoutRepository {
    fn save(&mut self, workout: &Workout) -> Result<Uuid, RepositoryError>;
    fn find(&self, id: Uuid) -> Result<Option<Workout>, RepositoryError>;
    fn list(&self) -> Result<Vec<Workout>, RepositoryError>;
}

impl From<&str> for RepositoryError {
    fn from(err: &str) -> Self {
        RepositoryError::Storage(err.to_owned())
    }
}
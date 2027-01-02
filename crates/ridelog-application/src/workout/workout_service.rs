use super::{RepositoryError, WorkoutRepository};
use crate::workout::add_workout_request::AddWorkoutRequest;
use ridelog_core::workout::Workout;
use uuid::Uuid;
use crate::workout::add_workout_error::AddWorkoutError;

#[derive(Debug)]
pub struct WorkoutService<R: WorkoutRepository> {
    repo: R,
    default_ftw: u32,
}

impl<R: WorkoutRepository> WorkoutService<R> {
    pub fn new(repo: R, default_ftw: u32) -> Self {
        Self { repo, default_ftw }
    }

    pub fn add_workout(&mut self, request: AddWorkoutRequest) -> Result<Uuid, AddWorkoutError> {
        let workout = request
            .into_workout(self.default_ftw)
            .map_err(AddWorkoutError::Invalid)?;
        let id = self.repo.save(&workout).map_err(AddWorkoutError::Storage)?;
        Ok(id)
    }

    pub fn list_workouts(&self) -> Result<Vec<Workout>, RepositoryError> {
        self.repo.list()
    }
}

/*
First, move request() and full_request() (and their input fixtures) into the application crate's test_support.rs, since a second file now needs them. Then:

Valid request: returns an id, and list_workouts contains one workout whose id() matches.
Invalid request: returns Invalid carrying the exact problem list, and a following list_workouts is empty.
FTW: a request without one stores the service's default, and a request with one overrides it. Read them through ftw().
Ordering: add two requests with scrambled start times and check the list is oldest first.
Storage failure on save: the result is the Storage variant, and nothing is stored.
Storage failure on list: list_workouts returns the repository's error unchanged.
*/




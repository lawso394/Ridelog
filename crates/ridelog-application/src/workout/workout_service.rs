use super::WorkoutRepository;
use crate::workout::add_workout_request::AddWorkoutRequest;
use ridelog_core::workout::Workout;
use uuid::Uuid;

#[derive(Debug)]
pub enum WorkoutServiceError {
    TODO,
}

pub struct WorkoutService<R: WorkoutRepository> {
    repo: R,
    default_ftw: u32,
}

impl<R: WorkoutRepository> WorkoutService<R> {
    pub fn new(repo: R, default_ftw: u32) -> Self {
        Self { repo, default_ftw }
    }

    /*pub fn add_workout(&mut self, request: AddWorkoutRequest) -> Result<Uuid, WorkoutServiceError> {
        self.repo.save()
    }
    pub fn list_workouts(&self) -> Result<Vec<Workout>, WorkoutServiceError> { /* ... */ }*/
}

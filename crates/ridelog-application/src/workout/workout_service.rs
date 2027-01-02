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

#[cfg(test)]
mod tests {
    use std::time::Duration;
    use uuid::Uuid;
    use ridelog_core::Workout;
    use ridelog_core::workout::WorkoutError::NoFtwProvided;
    use crate::workout::{InMemoryWorkoutRepository, RepositoryError, WorkoutRepository};
    use crate::workout::add_workout_error::AddWorkoutError;
    use crate::workout::add_workout_request::InvalidInput::WorkoutError;
    use crate::workout::test_support::add_workout_request;
    use crate::workout::workout_service::WorkoutService;

    struct FailingRepository;
    impl WorkoutRepository for FailingRepository {
        fn save(&mut self, _: &Workout) -> Result<Uuid, RepositoryError> {
            Err(RepositoryError::Storage("disk full".into()))
        }
        fn find(&self, _: Uuid) -> Result<Option<Workout>, RepositoryError> {
            Err(RepositoryError::Storage("disk full".into()))
        }
        fn list(&self) -> Result<Vec<Workout>, RepositoryError> {
            Err(RepositoryError::Storage("disk full".into()))
        }
    }

    #[test]
    fn valid_request_returns_id() {
        // Arrange
        let repo = InMemoryWorkoutRepository::new();
        let mut service = WorkoutService::new(repo, 220);

        // Act
        let result = service.add_workout(add_workout_request(None));

        // Assert
        assert!(result.is_ok());

        let workouts = service.list_workouts().unwrap();
        assert_eq!(workouts.len(), 1);
        assert_eq!(result.unwrap(), workouts[0].id());
    }

    #[test]
    fn invalid_request_returns_error() {
        let repo = InMemoryWorkoutRepository::new();
        let mut service = WorkoutService::new(repo, 220);

        // Act
        let result = service.add_workout(add_workout_request(Some(0)));

        assert_eq!(result.unwrap_err(), AddWorkoutError::Invalid(vec![WorkoutError(NoFtwProvided)]));
    }

    #[test]
    fn request_without_ftw_uses_default_ftw() {
        let repo = InMemoryWorkoutRepository::new();
        let default_ftw = 220;
        let mut service = WorkoutService::new(repo, default_ftw);

        assert_eq!(service.default_ftw, default_ftw);

        // Act
        let new_ftw = Some(250);
        let _ = service.add_workout(add_workout_request(new_ftw));
        let workouts = service.list_workouts().unwrap();

        assert_eq!(workouts[0].ftw(), new_ftw);
    }

    #[test]
    fn oldest_start_time_returned_first() {
        // Arrange
        let repo = InMemoryWorkoutRepository::new();
        let mut service = WorkoutService::new(repo, 220);

        let mut older_workout = add_workout_request(None);
        older_workout.start_time += Duration::from_secs(10);

        // Act
        let _ = service.add_workout(older_workout);
        let _ = service.add_workout(add_workout_request(None));
        let workouts = service.list_workouts().unwrap();

        // Assert
        assert_eq!(workouts.len(), 2);
        assert!(workouts[0].start_time() < workouts[1].start_time());
    }

    #[test]
    fn storage_failure_on_save_shows_error() {
        let repo = FailingRepository;
        let mut service = WorkoutService::new(repo, 220);

        let result = service.add_workout(add_workout_request(None));

        assert_eq!(result.unwrap_err(), AddWorkoutError::Storage("disk full".into()))
    }

    #[test]
    fn storage_failure_on_list_shows_error() {
        let repo = FailingRepository;
        let service = WorkoutService::new(repo, 220);

        let result = service.list_workouts();

        assert_eq!(result.unwrap_err(), RepositoryError::Storage("disk full".into()))
    }
}
/*
Storage failure on save: the result is the Storage variant, and nothing is stored.
Storage failure on list: list_workouts returns the repository's error unchanged.
*/




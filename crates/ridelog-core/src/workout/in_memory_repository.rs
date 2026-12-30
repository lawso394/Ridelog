use super::{RepositoryError, Workout, WorkoutRepository};
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, Default)]
pub struct InMemoryWorkoutRepository {
    workouts: HashMap<Uuid, Workout>,
}

impl InMemoryWorkoutRepository {
    pub fn new() -> Self {
        Self::default()
    }
}

impl WorkoutRepository for InMemoryWorkoutRepository {
    /// Save or replace a new workout
    fn save(&mut self, workout: &Workout) -> Result<(), RepositoryError> {
        self.workouts.insert(workout.id, workout.clone());
        Ok(())
    }

    /// Look the id up and return a clone, or Ok(None) if it isn't there.
    fn find(&self, id: Uuid) -> Result<Option<Workout>, RepositoryError> {
        Ok(self.workouts.get(&id).cloned())
    }

    /// Collect clones of all values, then sort by start_time
    /// (with a tiebreaker) so the order never depends on the map.
    fn list(&self) -> Result<Vec<Workout>, RepositoryError> {
        let mut values: Vec<Workout> = self.workouts.values().cloned().collect();
        values.sort_by_key(|w| (w.start_time, w.id));
        Ok(values)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workout::{Summary, Zone, Zones};
    use jiff::Timestamp;
    use std::time::Duration;

    fn workout(start_time: Timestamp) -> Workout {
        let summary =
            Summary::new(575, 21.2, Duration::from_secs(44 * 60 + 50)).expect("valid summary");
        Workout::new(start_time, Some(220), summary).unwrap()
    }

    fn zones() -> Zones {
        Zones::new(
            Zone::new(Duration::from_secs(15 * 60 + 38), 35).unwrap(),
            Zone::new(Duration::from_secs(6 * 60 + 34), 15).unwrap(),
            Zone::new(Duration::from_secs(2 * 60 + 32), 6).unwrap(),
            Zone::new(Duration::from_secs(7 * 60 + 36), 17).unwrap(),
            Zone::new(Duration::from_secs(12 * 60 + 30), 28).unwrap(),
        )
        .expect("Valid Zones")
    }

    #[test]
    fn find_returns_saved_workout() {
        // Arrange
        let mut repo = InMemoryWorkoutRepository::new();
        let timestamp: Timestamp = "2026-12-30T16:45:00+10:30".parse().unwrap();
        let workout = workout(timestamp);

        // Act
        let _ = repo.save(&workout);
        let saved_workout = repo.find(workout.id).expect("workout not found");

        assert_eq!(Some(workout), saved_workout);
    }

    #[test]
    fn find_returns_nonexistent_workout() {
        let repo = InMemoryWorkoutRepository::new();
        let saved_workout = repo.find(Uuid::nil()).expect("workout not found");

        assert_eq!(None, saved_workout);
    }

    #[test]
    fn updating_saved_workout_is_valid() {
        // Arrange
        let mut repo = InMemoryWorkoutRepository::new();
        let timestamp: Timestamp = "2026-12-30T16:45:00+10:30".parse().unwrap();
        let mut workout = workout(timestamp);

        let _ = repo.save(&workout);
        let saved_repo = repo.find(workout.id).expect("storage not found").unwrap();
        assert_eq!(saved_repo.zones, None);

        // Act
        let _ = workout.add_zones(zones());
        let _ = repo.save(&workout);

        // Assert
        let saved_repo = repo.find(workout.id).expect("storage not found").unwrap();
        assert_eq!(saved_repo.zones.unwrap(), zones());
    }

    #[test]
    fn list_ordered_by_start_time() {
        // Arrange
        let mut repo = InMemoryWorkoutRepository::new();

        // Later added first
        let newer_timestamp: Timestamp = "2026-12-30T16:47:00+10:30".parse().unwrap();
        let _ = repo.save(&workout(newer_timestamp));

        let older_timestamp: Timestamp = "2026-12-30T16:45:00+10:30".parse().unwrap();
        let _ = repo.save(&workout(older_timestamp));

        // Act
        let workouts = repo.list().expect("storage not found");
        assert_eq!(workouts.len(), 2);
        assert_eq!(workouts[0].start_time, older_timestamp);
        assert_eq!(workouts[1].start_time, newer_timestamp);
    }

    #[test]
    fn stored_workouts_are_copies() {
        // Arrange
        let mut repo = InMemoryWorkoutRepository::new();
        let timestamp: Timestamp = "2026-12-30T16:45:00+10:30".parse().unwrap();
        let mut workout = workout(timestamp);
        repo.save(&workout).expect("storage not found");

        // Act - change repo
        workout.add_zones(zones()).expect("storage failed to add");
        let saved_workout = repo.find(workout.id).expect("storage not found").unwrap();

        // Assert
        assert_ne!(saved_workout, workout);
    }
}

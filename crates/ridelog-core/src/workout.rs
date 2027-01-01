use jiff::Timestamp;
use uuid::Uuid;
mod add_workout_error;
mod add_workout_request;
mod averages;
mod in_memory_repository;
mod max_avg;
mod repository;
mod summary;
mod workout_service;
mod zone;
mod zones;

#[cfg(test)]
mod test_support;

pub use averages::Averages;
pub use max_avg::MaxAvg;
pub use max_avg::MaxAvgError;
pub use repository::{RepositoryError, WorkoutRepository};
pub use summary::Summary;
pub use summary::SummaryError;
pub use zone::Zone;
pub use zone::ZoneError;
pub use zones::Zones;
pub use zones::ZonesError;

#[derive(Debug, PartialEq, Eq)]
pub enum WorkoutError {
    DuplicateData,
    NoFtwProvided,
    ZonesDurationMismatch,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Workout {
    id: Uuid,
    start_time: Timestamp,
    ftw: Option<u32>,
    summary: Summary,
    averages: Option<Averages>,
    zones: Option<Zones>,
}

impl Workout {
    pub fn new(
        start_time: Timestamp,
        ftw: Option<u32>,
        summary: Summary,
    ) -> Result<Self, WorkoutError> {
        if ftw == Some(0) {
            return Err(WorkoutError::NoFtwProvided);
        }

        Ok(Self {
            id: Uuid::now_v7(),
            start_time,
            ftw,
            summary,
            averages: None,
            zones: None,
        })
    }

    pub fn add_averages(&mut self, averages: Averages) -> Result<(), WorkoutError> {
        if self.averages.is_some() {
            return Err(WorkoutError::DuplicateData);
        }
        self.averages = Some(averages);
        Ok(())
    }

    pub fn add_zones(&mut self, zones: Zones) -> Result<(), WorkoutError> {
        if self.ftw.is_none() {
            return Err(WorkoutError::NoFtwProvided);
        }
        if self.zones.is_some() {
            return Err(WorkoutError::DuplicateData);
        }

        // Check zones match summary duration
        if zones.total_time() != Some(self.summary.duration()) {
            return Err(WorkoutError::ZonesDurationMismatch);
        }
        self.zones = Some(zones);
        Ok(())
    }

    fn id(self) -> Uuid {
        self.id
    }

    fn start_time(self) -> Timestamp {
        self.start_time
    }

    fn ftw(self) -> Option<u32> {
        self.ftw
    }

    fn summary(self) -> Summary {
        self.summary
    }

    fn averages(self) -> Option<Averages> {
        self.averages
    }

    fn zones(self) -> Option<Zones> {
        self.zones
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    /// Helper for a dummy timestamp
    fn start_time() -> Timestamp {
        "2026-12-29T06:15:00Z"
            .parse()
            .expect("valid timestamp literal")
    }

    fn summary(offset: u64) -> Summary {
        Summary::new(575, 21.2, Duration::from_secs(44 * 60 + 50 + offset)).expect("valid summary")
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

    fn averages() -> Averages {
        Averages::new(
            MaxAvg::new(592, 176).unwrap(),
            MaxAvg::new(134, 75).unwrap(),
            MaxAvg::new(56, 27).unwrap(),
        )
    }

    #[test]
    fn accepts_sample_values() {
        let workout = Workout::new(start_time(), Some(220), summary(0)).expect("valid workout");

        assert_eq!(
            workout,
            Workout {
                id: workout.id,
                start_time: start_time(),
                ftw: Some(220),
                summary: summary(0),
                averages: None,
                zones: None,
            }
        );
    }

    #[test]
    fn check_ids() {
        let workout = Workout::new(start_time(), Some(220), summary(0)).expect("valid workout");

        let workout2 = Workout::new(start_time(), Some(220), summary(0)).expect("valid workout");

        assert_ne!(workout.id, workout2.id);
    }

    #[test]
    fn reject_zero_ftw() {
        let workout = Workout::new(start_time(), Some(0), summary(0));
        assert_eq!(workout, Err(WorkoutError::NoFtwProvided));
    }

    #[test]
    fn add_average_stores_averages() {
        let mut workout = Workout::new(start_time(), Some(220), summary(0)).expect("valid workout");

        workout.add_averages(averages()).expect("valid workout");

        assert_eq!(workout.averages, Some(averages()));
    }

    #[test]
    fn duplicate_averages_fails() {
        let mut workout = Workout::new(start_time(), Some(220), summary(0)).expect("valid workout");

        workout.add_averages(averages()).expect("valid workout");
        let result = workout.add_averages(averages());
        assert_eq!(result, Err(WorkoutError::DuplicateData));
    }

    #[test]
    fn cannot_add_zones_without_ftw() {
        let mut workout = Workout::new(start_time(), None, summary(0)).expect("valid workout");

        let result = workout.add_zones(zones());
        assert_eq!(result, Err(WorkoutError::NoFtwProvided));
        assert_eq!(workout.zones, None);
    }

    #[test]
    fn add_zones_matches_duration() {
        let mut workout = Workout::new(start_time(), Some(220), summary(0)).expect("valid workout");

        workout.add_zones(zones()).expect("valid workout");
        assert_eq!(workout.zones, Some(zones()))
    }

    #[test]
    fn add_zones_mismatching_duration_throws_error() {
        let mut workout = Workout::new(start_time(), Some(220), summary(1)).expect("valid workout");

        let result = workout.add_zones(zones());
        assert_eq!(workout.zones, None);
        assert_eq!(result, Err(WorkoutError::ZonesDurationMismatch));
    }

    #[test]
    fn add_zones_does_not_allow_duplicate_zones() {
        let mut workout = Workout::new(start_time(), Some(220), summary(0)).expect("valid workout");

        workout.add_zones(zones()).expect("valid workout");
        let result = workout.add_zones(zones());
        assert_eq!(result, Err(WorkoutError::DuplicateData));
    }
}

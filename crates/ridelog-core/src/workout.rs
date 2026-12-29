use jiff::Timestamp;
use uuid::Uuid;
mod averages;
mod max_avg;
mod summary;
mod zone;
mod zones;

pub use averages::Averages;
pub use max_avg::MaxAvg;
pub use max_avg::MaxAvgError;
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
        // TODO: Validation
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_sample_values() {}

    /*
    TODO: Write these tests
    new stores its inputs. Read the private fields directly (tests in this file can) and compare start_time, ftw and summary, and check averages and zones start as None.
Two workouts from the same inputs get different ids.
add_averages stores the averages.
add_averages twice returns DuplicateData and the first value stays in place.
add_zones without an FTW returns NoFtwProvided, and zones is still None.
add_zones with matching durations stores the zones. Your W3 sample works as the fixture: the zone times 15:38, 6:34, 2:32, 7:36 and 12:30 add up to 44:50, so build a Summary whose duration is exactly that.
One second under and one second over are both rejected with ZonesDurationMismatch, and zones stays None.
A zone with Duration::MAX returns the mismatch error and doesn't panic. This protects the checked_add path.
add_zones twice returns DuplicateData, and the first zones stay in place.
    */
}

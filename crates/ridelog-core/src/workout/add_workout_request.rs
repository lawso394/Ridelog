mod averages_input;
mod invalid_input;
mod max_avg_input;
mod summary_input;
mod zone_input;
mod zones_input;

use crate::workout::Workout;
use crate::workout::add_workout_request::averages_input::AveragesInput;
use crate::workout::add_workout_request::invalid_input::InvalidInput;
use crate::workout::add_workout_request::summary_input::SummaryInput;
use crate::workout::add_workout_request::zones_input::ZonesInput;
use jiff::Timestamp;

#[derive(Debug, Clone, PartialEq)]
pub struct AddWorkoutRequest {
    pub start_time: Timestamp,
    pub ftw: Option<u32>,
    pub summary: SummaryInput,
    pub averages: Option<AveragesInput>,
    pub zones: Option<ZonesInput>,
}

impl AddWorkoutRequest {
    pub(super) fn into_workout(self, default_ftw: u32) -> Result<Workout, Vec<InvalidInput>> {
        let mut problems = Vec::new();

        // Stage 1: convert every part, recording every failure
        let summary = self.summary.to_summary().map_err(|e| problems.push(e)).ok();
        let averages = self
            .averages
            .map(|a| a.to_averages())
            .transpose()
            .map_err(|mut e| problems.append(&mut e))
            .ok();
        let zones = self
            .zones
            .map(|z| z.to_zones())
            .transpose()
            .map_err(|mut e| problems.append(&mut e))
            .ok();

        let (Some(summary), Some(averages), Some(zones)) = (summary, averages, zones) else {
            return Err(problems);
        };

        // Stage 2: build, then attach what was supplied
        let ftw = Some(self.ftw.unwrap_or(default_ftw));
        let mut workout = Workout::new(self.start_time, ftw, summary)
            .map_err(|e| vec![InvalidInput::Workout(e)])?;

        if let Some(a) = averages {
            if let Err(e) = workout.add_averages(a) {
                problems.push(InvalidInput::Workout(e));
            }
        }
        if let Some(z) = zones {
            if let Err(e) = workout.add_zones(z) {
                problems.push(InvalidInput::Workout(e));
            }
        }

        if problems.is_empty() {
            Ok(workout)
        } else {
            Err(problems)
        }
    }
}

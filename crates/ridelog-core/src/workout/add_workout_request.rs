use std::time::Duration;
use jiff::Timestamp;
use crate::workout::{Averages, MaxAvg, MaxAvgError, Summary, SummaryError, Workout, WorkoutError, Zone, ZoneError, Zones, ZonesError};

#[derive(Debug, PartialEq)]
pub enum InvalidInput {
    Summary(SummaryError),
    Workout(WorkoutError),
    Watt(MaxAvgError),
    Rpm(MaxAvgError),
    Kmh(MaxAvgError),
    Zones(ZonesError),
    RedZone(ZoneError),
    YellowZone(ZoneError),
    GreenZone(ZoneError),
    BlueZone(ZoneError),
    WhiteZone(ZoneError),
}

#[derive(Debug, Clone, PartialEq)]
pub struct AddWorkoutRequest {
    pub start_time: Timestamp,
    pub ftw: Option<u32>,
    pub summary: SummaryInput,
    pub averages: Option<AveragesInput>,
    pub zones: Option<ZonesInput>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SummaryInput { pub kcal: u32, pub km: f64, pub duration: Duration }

#[derive(Debug, Clone, PartialEq)]
pub struct MaxAvgInput { pub max: u32, pub avg: u32 }

#[derive(Debug, Clone, PartialEq)]
pub struct AveragesInput {
    pub watt: MaxAvgInput,
    pub rpm: MaxAvgInput,
    pub kmh: MaxAvgInput,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ZoneInput { pub time_in_zone: Duration, pub percentage: u32 }

#[derive(Debug, Clone, PartialEq)]
pub struct ZonesInput {
    pub red: ZoneInput,
    pub yellow: ZoneInput,
    pub green: ZoneInput,
    pub blue: ZoneInput,
    pub white: ZoneInput,
}

impl SummaryInput {
    fn to_summary(&self) -> Result<Summary, InvalidInput> {
        match Summary::new(self.kcal, self.km, self.duration) {
            Ok(summary) => Ok(summary),
            Err(e) => Err(InvalidInput::Summary(e)),
        }
    }
}

impl MaxAvgInput {
    fn to_max_avg(&self) -> Result<MaxAvg, MaxAvgError> {
        MaxAvg::new(self.max, self.avg)
    }
}

impl AveragesInput {
    fn to_averages(&self) -> Result<Averages, Vec<InvalidInput>> {
        let watts = self.watt.to_max_avg();
        let rpm = self.rpm.to_max_avg();
        let kmh = self.kmh.to_max_avg();

        match (watts, rpm, kmh) {
            (Ok(w), Ok(r), Ok(k)) => Ok(Averages::new(w, r, k)),
            (w, r, k) => {
                let mut problems = Vec::new();
                if let Err(e) = w { problems.push(InvalidInput::Watt(e)); }
                if let Err(e) = r { problems.push(InvalidInput::Rpm(e)); }
                if let Err(e) = k { problems.push(InvalidInput::Kmh(e)); }
                Err(problems)
            }
        }
    }
}

impl ZoneInput {
    fn to_zone(&self) -> Result<Zone, ZoneError> {
       Zone::new(self.time_in_zone, self.percentage)
    }
}

impl ZonesInput {
    fn to_zones(&self) -> Result<Zones, Vec<InvalidInput>> {
        let red = self.red.to_zone();
        let yellow = self.yellow.to_zone();
        let green = self.green.to_zone();
        let blue = self.blue.to_zone();
        let white = self.white.to_zone();
        let mut problems = Vec::new();

        match (red, yellow, green, blue, white) {
            (Ok(r), Ok(y), Ok(g), Ok(b), Ok(w)) => {
                match Zones::new(r, y, g, b, w) {
                    Ok(z) => Ok(z),
                    Err(e) => {
                        problems.push(InvalidInput::Zones(e));
                        Err(problems)
                    }
                }
            },
            (r, y, g, b, w) => {
                if let Err(e) = r { problems.push(InvalidInput::RedZone(e)); }
                if let Err(e) = y { problems.push(InvalidInput::YellowZone(e)); }
                if let Err(e) = g { problems.push(InvalidInput::GreenZone(e)); }
                if let Err(e) = b { problems.push(InvalidInput::BlueZone(e)); }
                if let Err(e) = w { problems.push(InvalidInput::WhiteZone(e)); }
                Err(problems)
            }
        }
    }
}
impl AddWorkoutRequest {
    pub(super) fn into_workout(self, default_ftw: u32) -> Result<Workout, Vec<InvalidInput>> {
        let mut problems = Vec::new();

        // Stage 1: convert every part, recording every failure
        let summary = self.summary.to_summary()
            .map_err(|e| problems.push(e))
            .ok();
        let averages = self.averages.map(|a| a.to_averages()).transpose()
            .map_err(|mut e| problems.append(&mut e))
            .ok();
        let zones = self.zones.map(|z| z.to_zones()).transpose()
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

        if problems.is_empty() { Ok(workout) } else { Err(problems) }
    }
}
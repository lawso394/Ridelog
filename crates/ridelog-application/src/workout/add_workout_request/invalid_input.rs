use ridelog_core::workout::{MaxAvgError, SummaryError, WorkoutError, ZoneError, ZonesError};

#[derive(Debug, PartialEq)]
pub enum InvalidInput {
    Summary(SummaryError),
    WorkoutError(WorkoutError),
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

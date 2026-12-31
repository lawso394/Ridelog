use std::time::Duration;
use crate::workout::{Zone, ZoneError};

#[derive(Debug, Clone, PartialEq)]
pub struct ZoneInput { pub time_in_zone: Duration, pub percentage: u32 }

impl ZoneInput {
    pub(crate) fn to_zone(&self) -> Result<Zone, ZoneError> {
        Zone::new(self.time_in_zone, self.percentage)
    }
}
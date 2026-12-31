use crate::workout::{MaxAvg, MaxAvgError};

#[derive(Debug, Clone, PartialEq)]
pub struct MaxAvgInput { pub max: u32, pub avg: u32 }

impl MaxAvgInput {
    pub(crate) fn to_max_avg(&self) -> Result<MaxAvg, MaxAvgError> {
        MaxAvg::new(self.max, self.avg)
    }
}
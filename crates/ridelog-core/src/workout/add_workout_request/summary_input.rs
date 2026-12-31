use std::time::Duration;
use super::invalid_input::InvalidInput;
use crate::workout::Summary;

#[derive(Debug, Clone, PartialEq)]
pub struct SummaryInput { pub kcal: u32, pub km: f64, pub duration: Duration }

impl SummaryInput {
    pub(crate) fn to_summary(&self) -> Result<Summary, InvalidInput> {
        match Summary::new(self.kcal, self.km, self.duration) {
            Ok(summary) => Ok(summary),
            Err(e) => Err(InvalidInput::Summary(e)),
        }
    }
}
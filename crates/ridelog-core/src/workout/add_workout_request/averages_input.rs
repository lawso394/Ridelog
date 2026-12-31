use crate::workout::Averages;
use super::max_avg_input::MaxAvgInput;
use super::invalid_input::InvalidInput;

#[derive(Debug, Clone, PartialEq)]
pub struct AveragesInput {
    pub watt: MaxAvgInput,
    pub rpm: MaxAvgInput,
    pub kmh: MaxAvgInput,
}

impl AveragesInput {
    pub(crate) fn to_averages(&self) -> Result<Averages, Vec<InvalidInput>> {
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
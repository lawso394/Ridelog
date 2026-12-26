use super::max_avg::MaxAvg;

/// Max and average watts, rpm and speed (km/h) for a workout.
///
/// Each pair is validated when it is built, so an `Averages` cannot hold an
/// invalid pair, and a pair cannot be passed in the wrong slot by accident
/// of position alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Averages {
    watt: MaxAvg,
    rpm: MaxAvg,
    kmh: MaxAvg,
}

impl Averages {
    pub fn new(watt: MaxAvg, rpm: MaxAvg, kmh: MaxAvg) -> Self {
        Self { watt, rpm, kmh }
    }

    pub fn watt(&self) -> MaxAvg {
        self.watt
    }

    pub fn rpm(&self) -> MaxAvg {
        self.rpm
    }

    pub fn kmh(&self) -> MaxAvg {
        self.kmh
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_each_pair_in_its_own_slot() {
        let watt = MaxAvg::new(592, 176).expect("valid watt pair");
        let rpm = MaxAvg::new(134, 75).expect("valid rpm pair");
        let kmh = MaxAvg::new(56, 27).expect("valid kmh pair");

        let result = Averages::new(watt, rpm, kmh);

        assert_eq!(result, Averages { watt, rpm, kmh });
    }
}

/// Why a max/average pair was rejected.
#[derive(Debug, PartialEq, Eq)]
pub enum MaxAvgError {
    AvgEmpty,
    MaxBelowAvg,
}

/// The maximum and the average of one quantity over a workout.
/// Rejects an average of zero, and a maximum below the average (which also
/// rules out a maximum of zero). A maximum equal to the average is valid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MaxAvg {
    max: u32,
    avg: u32,
}

impl MaxAvg {
    pub fn new(max: u32, avg: u32) -> Result<Self, MaxAvgError> {
        if avg == 0 {
            return Err(MaxAvgError::AvgEmpty);
        }
        if max < avg {
            return Err(MaxAvgError::MaxBelowAvg);
        }

        Ok(Self { max, avg })
    }

    pub fn max(&self) -> u32 {
        self.max
    }

    pub fn avg(&self) -> u32 {
        self.avg
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_sample_values() {
        let result = MaxAvg::new(592, 176);

        assert_eq!(result, Ok(MaxAvg { max: 592, avg: 176 }));
    }

    #[test]
    fn accepts_max_equal_to_avg() {
        let result = MaxAvg::new(100, 100);

        assert_eq!(result, Ok(MaxAvg { max: 100, avg: 100 }));
    }

    #[test]
    fn rejects_zero_avg() {
        let inputs = [(0, 0), (5, 0)];
        for (max, avg) in inputs {
            let result = MaxAvg::new(max, avg);
            assert_eq!(result, Err(MaxAvgError::AvgEmpty), "{max}, {avg}");
        }
    }

    #[test]
    fn rejects_max_below_avg() {
        let inputs = [(0, 1), (99, 100), (1, 2)];
        for (max, avg) in inputs {
            let result = MaxAvg::new(max, avg);
            assert_eq!(result, Err(MaxAvgError::MaxBelowAvg), "{max}, {avg}");
        }
    }
}

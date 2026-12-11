use crate::Hairball;
use std::cmp::Ordering;

impl Ord for Hairball {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self.significand == 0.0, other.significand == 0.0) {
            (true, true) => Ordering::Equal,
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (false, false) => self
                .exponent
                .cmp(&other.exponent)
                .then_with(|| self.significand.total_cmp(&other.significand))
        }
    }
}

impl PartialOrd for Hairball {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Eq for Hairball {}

impl PartialEq for Hairball {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

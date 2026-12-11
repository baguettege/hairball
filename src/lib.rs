//! A floating-point number type with a huge exponent range for incremental games.

mod cmp;

/// A non-negative, finite number stored as `significand × 10^exponent`.
/// 
/// The value is either zero (both the significand and exponent are zero), or
/// [`significand`](Self::significand) is in `1.0..10.0`. Precision is that of
/// an [`f64`] significand.
#[derive(Debug, Clone, Copy)]
pub struct Hairball {
    significand: f64,
    exponent: i64,
}

impl Hairball {
    /// The smallest value that can be represented, `0e0`.
    pub const ZERO: Self = Self {
        significand: 0.0,
        exponent: 0,
    };

    /// The largest value that can be represented, `9.999999999999998e9223372036854775807`.
    pub const MAX: Self = Self {
        significand: 10f64.next_down(),
        exponent: i64::MAX,
    };

    /// Creates a value equal to `significand × 10^exponent`.
    /// 
    /// See [`try_new`](Self::try_new), the non-panicking version, for more details.
    /// 
    /// # Panics
    /// 
    /// Panics if [`try_new`](Self::try_new) returns [`Err`].
    #[must_use]
    #[track_caller]
    pub const fn new(significand: f64, exponent: i64) -> Self {
        match Self::try_new(significand, exponent) {
            Ok(value) => value,
            Err(SignificandError::NotFinite) => panic!("significand must be finite"),
            Err(SignificandError::Negative) => panic!("significand must be non-negative"),
        }
    }

    /// Creates a value equal to `significand × 10^exponent`.
    /// 
    /// The result is normalized so that its stored significand is in `1.0..10.0`
    /// (or 0.0 if the value is zero), with the exponent adjusted accordingly.
    /// 
    /// If the value is too large or too small to represent, it saturates to
    /// [`MAX`](Self::MAX) or [`ZERO`](Self::ZERO) respectively.
    /// 
    /// # Errors
    /// 
    /// Returns [`Err`] if `significand` is non-finite or negative.
    pub const fn try_new(mut significand: f64, mut exponent: i64) -> Result<Self, SignificandError> {
        if !significand.is_finite() {
            return Err(SignificandError::NotFinite);
        }

        if significand < 0.0 {
            return Err(SignificandError::Negative);
        }

        if significand == 0.0 {
            return Ok(Self::ZERO);
        }

        while significand >= 10.0 {
            significand /= 10.0;
            
            match exponent.checked_add(1) {
                None => return Ok(Self::MAX),
                Some(exp) => exponent = exp,
            }
        }

        while significand < 1.0 {
            significand *= 10.0;
            
            match exponent.checked_sub(1) {
                None => return Ok(Self::ZERO),
                Some(exp) => exponent = exp,
            }
        }

        Ok(Self { significand, exponent })
    }

    /// Returns the significand, which is in `1.0..10.0`, or `0.0` if the value is zero.
    #[must_use]
    pub const fn significand(&self) -> f64 {
        self.significand
    }

    /// Returns the exponent.
    #[must_use]
    pub const fn exponent(&self) -> i64 {
        self.exponent
    }
}

/// The error type returned by [`Hairball::try_new`] when given an invalid significand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum SignificandError {
    /// The significand was not finite.
    #[error("significand must be finite")]
    NotFinite,

    /// The significand was negative.
    #[error("significand must be non-negative")]
    Negative,
}

#[cfg(test)]
mod tests {
    use super::{Hairball, SignificandError};

    #[test]
    fn rejects_non_finite() {
        assert_eq!(Hairball::try_new(f64::NAN, 0), Err(SignificandError::NotFinite));
        assert_eq!(Hairball::try_new(f64::INFINITY, 0), Err(SignificandError::NotFinite));
        assert_eq!(Hairball::try_new(f64::NEG_INFINITY, 0), Err(SignificandError::NotFinite));
    }

    #[test]
    fn rejects_negative() {
        assert_eq!(Hairball::try_new(-1.0, 0), Err(SignificandError::Negative));
    }

    #[test]
    fn saturates_to_max() {
        assert_eq!(Hairball::new(10.0, i64::MAX), Hairball::MAX);
    }

    #[test]
    fn saturates_to_zero() {
        assert_eq!(Hairball::new(0.1, i64::MIN), Hairball::ZERO);
    }

    #[test]
    fn normalizes() {
        let v = Hairball::new(10.0, 0);
        assert_eq!(v.significand, 1.0);
        assert_eq!(v.exponent, 1);

        let v = Hairball::new(0.1, 0);
        assert_eq!(v.significand, 1.0);
        assert_eq!(v.exponent, -1);
    }
}

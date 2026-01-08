//! Logarithmic function implementation.
//!
//! A logarithmic function represents diminishing growth patterns
//! with a configurable base: f(x) = log_b(x)
//!
//! # Mathematical Properties
//!
//! - **Function**: f(x) = log_b(x) where b > 0, b ≠ 1
//! - **Integral**: ∫ log_b(x) dx = (x·ln(x) - x) / ln(b) + C
//! - **Domain**: (0, +∞)
//! - **Range**: All real numbers (-∞, +∞)
//!
//! # Special Cases
//!
//! - When b = e (Euler's number), represents the natural logarithm ln(x)
//! - When b = 10, represents the common logarithm log₁₀(x)
//! - Undefined for x ≤ 0 and b = 1

use num::Float;
use serde::{Deserialize, Serialize};
/* use bevy::reflect::Reflect; */
use crate::ParameterFunctions::{
    ParameterFunctionCalculation,
    error_handling::{ParameterFunctionIntegralError, ParameterFunctionValueError},
};

/// A logarithmic function with configurable base.
///
/// Mathematically represents f(x) = log_b(x) where b is the base.
///
/// # Examples
///
/// ```ignore
/// let log2 = LogarithmicFunction::new(2.0).unwrap();
/// assert_eq!(log2.get_value(8.0).unwrap(), 3.0); // log₂(8) = 3
///
/// let natural = LogarithmicFunction::default(); // base = e
/// ```
#[derive(/* Reflect, */ Serialize, Deserialize, Clone)]
pub struct LogarithmicFunction<T: Float> {
    /// The base of the logarithmic function. Must be positive and not equal to 1.
    base: T,
}

impl<T: Float> LogarithmicFunction<T> {
    /// Creates a new logarithmic function with the specified base.
    ///
    /// # Arguments
    ///
    /// * `base` - The base of the logarithm. Must be positive and not equal to 1.
    ///
    /// # Returns
    ///
    /// A new `LogarithmicFunction`, or an error if the base is invalid.
    ///
    /// # Errors
    ///
    /// Returns `ParameterFunctionValueError::DomainViolation` if:
    /// - `base` is less than or equal to 0
    /// - `base` is equal to 1
    /// - `base` is NaN
    /// - `base` is infinite
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let log = LogarithmicFunction::new(10.0).unwrap();
    /// assert!(LogarithmicFunction::new(0.0).is_err());
    /// assert!(LogarithmicFunction::new(1.0).is_err());
    /// ```
    pub fn new(base: T) -> Result<Self, ParameterFunctionValueError> {
        if base.is_nan() {
            return Err(ParameterFunctionValueError::DomainViolation(
                "Base cannot be NaN".to_string(),
            ));
        }
        if base.is_infinite() {
            return Err(ParameterFunctionValueError::DomainViolation(
                "Base cannot be infinite".to_string(),
            ));
        }
        if base <= T::zero() {
            return Err(ParameterFunctionValueError::DomainViolation(format!(
                "Base must be greater than 0, got {}",
                base.to_f64().unwrap_or(f64::NAN)
            )));
        }
        if base == T::one() {
            return Err(ParameterFunctionValueError::DomainViolation(
                "Base cannot be 1 (logarithm would be undefined)".to_string(),
            ));
        }

        Ok(Self { base })
    }
}

impl<T: Float> Default for LogarithmicFunction<T> {
    fn default() -> Self {
        Self {
            base: T::from(std::f32::consts::E).unwrap(),
        }
    }
}

impl<T: Float> ParameterFunctionCalculation<T> for LogarithmicFunction<T> {
    /// Evaluates the logarithmic function at the given point.
    ///
    /// Computes log_b(x) where b is the base.
    ///
    /// # Arguments
    ///
    /// * `x` - The input value. Must be positive.
    ///
    /// # Returns
    ///
    /// The value log_b(x), or an error if computation fails.
    ///
    /// # Errors
    ///
    /// Returns `ParameterFunctionValueError` if:
    /// - The input `x` is less than or equal to 0 (logarithm undefined)
    /// - The input `x` is NaN or infinite
    /// - The result is NaN or infinite
    fn get_value(&self, x: T) -> Result<T, ParameterFunctionValueError> {
        if x.is_nan() {
            return Err(ParameterFunctionValueError::nan());
        }
        if x.is_infinite() {
            return Err(ParameterFunctionValueError::infinite());
        }
        if x <= T::zero() {
            return Err(ParameterFunctionValueError::DomainViolation(format!(
                "Logarithm undefined for x <= 0, got x = {}",
                x.to_f64().unwrap_or(f64::NAN)
            )));
        }

        let result = x.log(self.base);

        if result.is_nan() {
            return Err(ParameterFunctionValueError::result_nan());
        }
        if result.is_infinite() {
            return Err(ParameterFunctionValueError::result_infinite());
        }

        Ok(result)
    }

    /// Computes the definite integral from 0 to `x`.
    ///
    /// For a logarithmic function f(x) = log_b(x), the integral is:
    /// ∫₀ˣ log_b(t) dt = (x·ln(x) - x) / ln(b)
    ///
    /// Note: The integral has a singularity at x = 0, so the lower bound
    /// is effectively approached as a limit.
    ///
    /// # Arguments
    ///
    /// * `x` - The upper bound of integration. Must be positive.
    ///
    /// # Returns
    ///
    /// The integral value, or an error if computation fails.
    ///
    /// # Errors
    ///
    /// Returns `ParameterFunctionIntegralError` if:
    /// - The input `x` is less than or equal to 0
    /// - The input `x` is NaN or infinite
    /// - The result is NaN or infinite
    fn get_integral(&self, x: T) -> Result<T, ParameterFunctionIntegralError> {
        if x.is_nan() {
            return Err(ParameterFunctionValueError::nan().into());
        }
        if x.is_infinite() {
            return Err(ParameterFunctionValueError::infinite().into());
        }
        if x <= T::zero() {
            return Err(ParameterFunctionValueError::DomainViolation(format!(
                "Integral undefined for x <= 0, got x = {}",
                x.to_f64().unwrap_or(f64::NAN)
            ))
            .into());
        }

        // ∫log_b(x) dx = x*ln(x)/ln(b) - x/ln(b) + C
        let ln_base = self.base.ln();
        let result = (x * x.ln() / ln_base) - (x / ln_base);

        if result.is_nan() {
            return Err(ParameterFunctionValueError::result_nan().into());
        }
        if result.is_infinite() {
            return Err(ParameterFunctionValueError::result_infinite().into());
        }

        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_rejects_zero_base() {
        let result = LogarithmicFunction::new(0.0);
        assert!(result.is_err());
    }

    #[test]
    fn test_new_rejects_one_base() {
        let result = LogarithmicFunction::new(1.0);
        assert!(result.is_err());
    }

    #[test]
    fn test_new_rejects_negative_base() {
        let result = LogarithmicFunction::new(-2.0);
        assert!(result.is_err());
    }

    #[test]
    fn test_new_rejects_nan_base() {
        let result = LogarithmicFunction::new(f32::NAN);
        assert!(result.is_err());
    }

    #[test]
    fn test_new_rejects_infinite_base() {
        let result = LogarithmicFunction::new(f32::INFINITY);
        assert!(result.is_err());
    }

    #[test]
    fn test_get_value_base_e() {
        let logf = LogarithmicFunction::default();
        let x = std::f32::consts::E;
        assert!((logf.get_value(x).unwrap() - 1.0).abs() < 1e-5);
    }

    #[test]
    fn test_get_value_custom_base() {
        let logf = LogarithmicFunction::new(2.0).unwrap();
        assert!((logf.get_value(8.0).unwrap() - 3.0).abs() < 1e-5); // log2(8) = 3
        assert!((logf.get_value(1.0).unwrap() - 0.0).abs() < 1e-5); // log2(1) = 0
    }

    #[test]
    fn test_get_value_rejects_zero() {
        let logf = LogarithmicFunction::default();
        assert!(logf.get_value(0.0).is_err());
    }

    #[test]
    fn test_get_value_rejects_negative() {
        let logf = LogarithmicFunction::default();
        assert!(logf.get_value(-5.0).is_err());
    }

    #[test]
    fn test_get_value_rejects_nan() {
        let logf = LogarithmicFunction::default();
        assert!(logf.get_value(f32::NAN).is_err());
    }

    #[test]
    fn test_get_integral_base_e() {
        let logf = LogarithmicFunction::default();
        let x = std::f32::consts::E;
        // e*ln(e) - e = e*1 - e = 0
        assert!((logf.get_integral(x).unwrap()).abs() < 1e-5);
    }

    #[test]
    fn test_get_integral_custom_base() {
        let logf = LogarithmicFunction::new(2.0).unwrap();
        let x = 8.0;
        let ln2 = 2.0_f32.ln();
        let expected = (8.0 * 8.0_f32.ln() / ln2) - (8.0 / ln2);
        assert!((logf.get_integral(x).unwrap() - expected).abs() < 1e-5);
    }

    #[test]
    fn test_get_integral_rejects_zero() {
        let logf = LogarithmicFunction::default();
        assert!(logf.get_integral(0.0).is_err());
    }

    #[test]
    fn test_get_integral_rejects_negative() {
        let logf = LogarithmicFunction::default();
        assert!(logf.get_integral(-5.0).is_err());
    }

    #[test]
    fn test_get_integral_rejects_nan() {
        let logf = LogarithmicFunction::default();
        assert!(logf.get_integral(f32::NAN).is_err());
    }
}

//  ____   _____  _   _   ____  _   _  __  __     _     ____   _  __ ____
// | __ ) | ____|| \ | | / ___|| | | ||  \/  |   / \   |  _ \ | |/ // ___|
// |  _ \ |  _|  |  \| || |    | |_| || |\/| |  / _ \  | |_) || ' / \___ \
// | |_) || |___ | |\  || |___ |  _  || |  | | / ___ \ |  _ < | . \  ___) |
// |____/ |_____||_| \_| \____||_| |_||_|  |_|/_/   \_\|_| \_\|_|\_\|____/
// -----------------------------------------------------------------------
#[cfg(feature = "benchmarking")]
mod benchmarks {
    use super::*;
    use divan::Bencher;
    use rand::Rng;
    use std::f64::consts::E;

    #[cfg(feature = "f64")]
    fn get_generic_log_function() -> LogarithmicFunction<f64> {
        let mut rng = rand::thread_rng();
        loop {
            let value = rng.gen_range(0.1..=20.0); // evita 0 e 1
            if (value - E).abs() > f64::EPSILON && (value - 10.0).abs() > f64::EPSILON && value != 1.0 {
                return LogarithmicFunction::new(value).unwrap();
            }
        }
    }

    #[cfg(not(feature = "f64"))]
    fn get_generic_log_function() -> LogarithmicFunction<f32> {
        let mut rng = rand::thread_rng();
        loop {
            let value = rng.gen_range(0.1..=20.0); // evita 0 e 1
            if (value - std::f32::consts::E).abs() > f32::EPSILON && (value - 10.0).abs() > f32::EPSILON && value != 1.0 {
                return LogarithmicFunction::new(value).unwrap();
            }
        }
    }

    #[cfg(feature = "f64")]
    fn get_natural_log_function() -> LogarithmicFunction<f64> {
        LogarithmicFunction::new(E).unwrap()
    }

    #[cfg(not(feature = "f64"))]
    fn get_natural_log_function() -> LogarithmicFunction<f32> {
        LogarithmicFunction::new(std::f32::consts::E).unwrap()
    }

    #[cfg(feature = "f64")]
    fn get_normal_log_function() -> LogarithmicFunction<f64> {
        LogarithmicFunction::new(10.0).unwrap()
    }

    #[cfg(not(feature = "f64"))]
    fn get_normal_log_function() -> LogarithmicFunction<f32> {
        LogarithmicFunction::new(10.0).unwrap()
    }

    //ln benchmarks

    #[divan::bench]
    fn natural_logarithm_function_value(bencher: Bencher) {
        let function = get_natural_log_function();
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                rng.random_range(0.00001..=10000.0)
            })
            .bench_values(|x| function.get_value(x).unwrap());
    }

    #[divan::bench]
    fn natural_logarithm_function_integral(bencher: Bencher) {
        let function = get_natural_log_function();
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                rng.random_range(0.00001..=10000.0)
            })
            .bench_values(|x| function.get_integral(x).unwrap());
    }

    #[divan::bench]
    fn natural_logarithm_function_integral_between(bencher: Bencher) {
        let function = get_natural_log_function();
        bencher
            .with_inputs(|| {
                let mut rng_1 = rand::rng();
                let mut rng_2 = rand::rng();
                (
                    rng_1.random_range(0.00001..=10000.0),
                    rng_2.random_range(0.00001..=10000.0),
                )
            })
            .bench_values(|x| function.get_integral_between(x.0, x.1).unwrap());
    }

    //normal log benchmarks

    #[divan::bench]
    fn normal_logarithm_function_value(bencher: Bencher) {
        let function = get_normal_log_function();
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                rng.random_range(0.00001..=10000.0)
            })
            .bench_values(|x| function.get_value(x).unwrap());
    }

    #[divan::bench]
    fn normal_logarithm_function_integral(bencher: Bencher) {
        let function = get_normal_log_function();
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                rng.random_range(0.00001..=10000.0)
            })
            .bench_values(|x| function.get_integral(x).unwrap());
    }

    #[divan::bench]
    fn normal_logarithm_function_integral_between(bencher: Bencher) {
        let function = get_normal_log_function();
        bencher
            .with_inputs(|| {
                let mut rng_1 = rand::rng();
                let mut rng_2 = rand::rng();
                (
                    rng_1.random_range(0.00001..=10000.0),
                    rng_2.random_range(0.00001..=10000.0),
                )
            })
            .bench_values(|x| function.get_integral_between(x.0, x.1).unwrap());
    }

    //generic base log benchmarks
    #[divan::bench]
    fn generic_logarithm_function_value(bencher: Bencher) {
        let function = get_generic_log_function();
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                rng.random_range(0.00001..=10000.0)
            })
            .bench_values(|x| function.get_value(x).unwrap());
    }

    #[divan::bench]
    fn generic_logarithm_function_integral(bencher: Bencher) {
        let function = get_generic_log_function();
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                rng.random_range(0.00001..=10000.0)
            })
            .bench_values(|x| function.get_integral(x).unwrap());
    }

    #[divan::bench]
    fn generic_logarithm_function_integral_between(bencher: Bencher) {
        let function = get_generic_log_function();
        bencher
            .with_inputs(|| {
                let mut rng_1 = rand::rng();
                let mut rng_2 = rand::rng();
                (
                    rng_1.random_range(0.00001..=10000.0),
                    rng_2.random_range(0.00001..=10000.0),
                )
            })
            .bench_values(|x| function.get_integral_between(x.0, x.1).unwrap());
    }
}

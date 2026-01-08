//! Logistic function implementation.
//!
//! A logistic function (sigmoid) represents S-shaped curves commonly used
//! for bounded growth patterns: f(x) = 1 / (1 + e^(-x))
//!
//! # Mathematical Properties
//!
//! - **Function**: f(x) = 1 / (1 + e^(-x))
//! - **Integral**: ∫ f(x) dx = ln(1 + e^x) + C
//! - **Domain**: All real numbers (-∞, +∞)
//! - **Range**: (0, 1)
//!
//! # Characteristics
//!
//! - Symmetric around the point (0, 0.5)
//! - Approaches 0 as x → -∞
//! - Approaches 1 as x → +∞
//! - Maximum slope at x = 0

use num::Float;
use serde::{Serialize, Deserialize};
/* use bevy::reflect::Reflect; */
use crate::ParameterFunctions::{
    ParameterFunctionCalculation,
    error_handling::{ParameterFunctionValueError, ParameterFunctionIntegralError}
};

/// A logistic (sigmoid) function.
///
/// Mathematically represents f(x) = 1 / (1 + e^(-x)), creating an S-shaped curve.
///
/// This function is particularly useful for:
/// - Smooth transitions between states
/// - Bounded growth patterns
/// - Probability-like outputs in the range (0, 1)
///
/// # Examples
///
/// ```ignore
/// let sigmoid = LogisticFunction::new();
/// assert_eq!(sigmoid.get_value(0.0).unwrap(), 0.5);
/// assert!(sigmoid.get_value(10.0).unwrap() > 0.999);
/// assert!(sigmoid.get_value(-10.0).unwrap() < 0.001);
/// ```
///
/// # Future Extensions
///
/// This could be extended to an enum supporting different sigmoid variants:
/// - Standard logistic
/// - Scaled logistic with custom steepness
/// - Shifted logistic with custom midpoint
#[derive(/* Reflect, */ Serialize, Deserialize, Clone)]
pub struct LogisticFunction<T: Float>{
    // Currently no parameters, but could be extended in the future
    _marker: std::marker::PhantomData<T>,
}

impl<T: Float> LogisticFunction<T> {
    /// Creates a new standard logistic function.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let f = LogisticFunction::new();
    /// ```
    pub fn new() -> Self {
        Self {
            _marker: std::marker::PhantomData,
        }
    }
}

impl<T: Float> Default for LogisticFunction<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Float> ParameterFunctionCalculation<T> for LogisticFunction<T> {
    /// Evaluates the logistic function at the given point.
    ///
    /// Computes f(x) = 1 / (1 + e^(-x))
    ///
    /// # Arguments
    ///
    /// * `x` - The input value.
    ///
    /// # Returns
    ///
    /// A value in the range (0, 1), or an error if computation fails.
    ///
    /// # Errors
    ///
    /// Returns `ParameterFunctionValueError` if:
    /// - The input `x` is NaN or infinite
    /// - The result is NaN or infinite (unlikely with standard implementation)
    ///
    /// # Properties
    ///
    /// - f(0) = 0.5
    /// - f(-∞) → 0
    /// - f(+∞) → 1
    fn get_value(&self, x: T) -> Result<T, ParameterFunctionValueError> {
        if x.is_nan() {
            return Err(ParameterFunctionValueError::nan());
        }
        if x.is_infinite() {
            return Err(ParameterFunctionValueError::infinite());
        }

        let result = T::one() / (T::one() + (-x).exp());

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
    /// For the logistic function f(x) = 1 / (1 + e^(-x)), the integral is:
    /// ∫₀ˣ f(t) dt = ln(1 + e^x) - ln(2)
    ///
    /// # Arguments
    ///
    /// * `x` - The upper bound of integration.
    ///
    /// # Returns
    ///
    /// The integral value, or an error if computation fails.
    ///
    /// # Errors
    ///
    /// Returns `ParameterFunctionIntegralError` if:
    /// - The input `x` is NaN or infinite
    /// - The result is NaN or infinite
    fn get_integral(&self, x: T) -> Result<T, ParameterFunctionIntegralError> {
        if x.is_nan() {
            return Err(ParameterFunctionValueError::nan().into());
        }
        if x.is_infinite() {
            return Err(ParameterFunctionValueError::infinite().into());
        }

        // ∫ 1/(1+e^(-x)) dx = ln(1 + e^x) + C
        // From 0 to x: ln(1 + e^x) - ln(1 + e^0) = ln(1 + e^x) - ln(2)
        let result = (T::one() + x.exp()).ln() - T::from(2.0).unwrap().ln();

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
    fn test_get_value_at_zero() {
        let f = LogisticFunction::new();
        assert!((f.get_value(0.0).unwrap() - 0.5).abs() < 1e-6);
    }

    #[test]
    fn test_get_value_at_positive() {
        let f = LogisticFunction::new();
        assert!(f.get_value(10.0).unwrap() > 0.999);
    }

    #[test]
    fn test_get_value_at_negative() {
        let f = LogisticFunction::new();
        assert!(f.get_value(-10.0).unwrap() < 0.001);
    }

    #[test]
    fn test_get_value_symmetry() {
        let f = LogisticFunction::new();
        let pos = f.get_value(2.0).unwrap();
        let neg = f.get_value(-2.0).unwrap();
        // f(x) + f(-x) should equal 1 due to symmetry
        assert!((pos + neg - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_get_value_nan_input() {
        let f = LogisticFunction::new();
        assert!(f.get_value(f32::NAN).is_err());
    }

    #[test]
    fn test_get_value_infinite_input() {
        let f = LogisticFunction::new();
        assert!(f.get_value(f32::INFINITY).is_err());
    }

    #[test]
    fn test_get_integral_at_zero() {
        let f = LogisticFunction::new();
        let val = f.get_integral(0.0).unwrap();
        // At x=0, integral should be 0
        assert!(val.abs() < 1e-6);
    }

    #[test]
    fn test_get_integral_at_positive() {
        let f = LogisticFunction::new();
        let val = f.get_integral(2.0).unwrap();
        // Should be positive
        assert!(val > 0.0);
    }

    #[test]
    fn test_get_integral_at_negative() {
        let f = LogisticFunction::new();
        let val = f.get_integral(-2.0).unwrap();
        // Should be negative
        assert!(val < 0.0);
    }

    #[test]
    fn test_get_integral_nan_input() {
        let f = LogisticFunction::new();
        assert!(f.get_integral(f32::NAN).is_err());
    }

    #[test]
    fn test_get_integral_infinite_input() {
        let f = LogisticFunction::new();
        assert!(f.get_integral(f32::INFINITY).is_err());
    }

    #[test]
    fn test_integral_monotonicity() {
        let f = LogisticFunction::new();
        // Integral should be monotonically increasing
        let i1 = f.get_integral(-2.0).unwrap();
        let i2 = f.get_integral(0.0).unwrap();
        let i3 = f.get_integral(2.0).unwrap();
        assert!(i1 < i2);
        assert!(i2 < i3);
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

    #[cfg(feature = "f64")]
    fn get_logistic_function() -> LogisticFunction<f64> {
        LogisticFunction::new()
    }

    #[cfg(not(feature = "f64"))]
    fn get_logistic_function() -> LogisticFunction<f32> {
        LogisticFunction::new()
    }

    #[divan::bench]
    fn logistic_function_value(bencher: Bencher) {
        let function = get_logistic_function();
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                rng.random_range(-1_000.0..=1_000.0)
            })
            .bench_values(|x| {
                function.get_value(x).unwrap()
            });
        }

    #[divan::bench]
    fn logistic_function_integral(bencher: Bencher) {
        let function = get_logistic_function();
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                rng.random_range(-10.0..=10.0)
            })
            .bench_values(|x| {
                function.get_integral(x).unwrap()
            });
        }

    #[divan::bench]
    fn logistic_function_integral_between(bencher: Bencher) {
        let function = get_logistic_function();
        bencher
            .with_inputs(|| {
                let mut rng_1 = rand::rng();
                let mut rng_2 = rand::rng();
                (rng_1.random_range(-10.0..=10.0), rng_2.random_range(-10.0..=10.0))

            })
            .bench_values(|x| {
                function.get_integral_between(x.0, x.1).unwrap()
            });
        }
}

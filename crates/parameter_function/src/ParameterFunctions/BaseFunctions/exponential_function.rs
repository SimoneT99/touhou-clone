//! Exponential function implementation.
//!
//! An exponential function represents exponential growth or decay patterns
//! with a configurable base: f(x) = b^x
//!
//! # Mathematical Properties
//!
//! - **Function**: f(x) = b^x where b > 0
//! - **Integral**: ∫ b^x dx = (1/ln(b)) · b^x + C
//! - **Domain**: All real numbers (-∞, +∞)
//! - **Range**: (0, +∞)
//!
//! # Special Cases
//!
//! - When b = e (Euler's number), the integral simplifies to e^x
//! - When b > 1, represents exponential growth
//! - When 0 < b < 1, represents exponential decay
//! - When b = 1, the function is constant f(x) = 1

use num::Float;
use serde::{Deserialize, Serialize};
/* use bevy::reflect::Reflect; */
use crate::ParameterFunctions::{
    ParameterFunctionCalculation,
    error_handling::{ParameterFunctionValueError, ParameterFunctionIntegralError}
};

/// An exponential function with configurable base.
///
/// Mathematically represents f(x) = b^x where b is the base.
///
/// # Examples
///
/// ```ignore
/// let exp = ExponentialFunction::new(2.0).unwrap();
/// assert_eq!(exp.get_value(3.0).unwrap(), 8.0); // 2^3 = 8
///
/// let natural = ExponentialFunction::default(); // base = e
/// ```
#[derive(/* Reflect, */ Serialize, Deserialize, Clone)]
pub struct ExponentialFunction<T: Float> {
    /// The base of the exponential function. Must be positive.
    base: T,
}

impl<T: Float> ExponentialFunction<T> {
    /// Creates a new exponential function with the specified base.
    ///
    /// # Arguments
    ///
    /// * `base` - The base of the exponential function. Must be positive.
    ///
    /// # Returns
    ///
    /// A new `ExponentialFunction`, or an error if the base is invalid.
    ///
    /// # Errors
    ///
    /// Returns `ParameterFunctionValueError::DomainViolation` if:
    /// - `base` is less than or equal to 0
    /// - `base` is NaN
    /// - `base` is infinite
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let exp = ExponentialFunction::new(2.0).unwrap();
    /// assert!(ExponentialFunction::new(0.0).is_err());
    /// assert!(ExponentialFunction::new(-1.0).is_err());
    /// ```
    pub fn new(base: T) -> Result<Self, ParameterFunctionValueError> {
        if base.is_nan() {
            return Err(ParameterFunctionValueError::DomainViolation(
                "Base cannot be NaN".to_string()
            ));
        }
        if base.is_infinite() {
            return Err(ParameterFunctionValueError::DomainViolation(
                "Base cannot be infinite".to_string()
            ));
        }
        if base <= T::zero() {
            return Err(ParameterFunctionValueError::DomainViolation(
                format!("Base must be greater than 0, got {}", base.to_f64().unwrap_or(f64::NAN))
            ));
        }

        Ok(Self { base })
    }
}

impl<T: Float> Default for ExponentialFunction<T> {
    fn default() -> Self {
        Self {
            base: T::from(std::f32::consts::E).unwrap(), // Euler's number, will this work?
        }
    }
}

impl<T: Float> ParameterFunctionCalculation<T> for ExponentialFunction<T> {
    /// Evaluates the exponential function at the given point.
    ///
    /// Computes b^x where b is the base.
    ///
    /// # Arguments
    ///
    /// * `x` - The exponent value.
    ///
    /// # Returns
    ///
    /// The value b^x, or an error if computation fails.
    ///
    /// # Errors
    ///
    /// Returns `ParameterFunctionValueError` if:
    /// - The input `x` is NaN or infinite
    /// - The result is NaN or infinite
    fn get_value(&self, x: T) -> Result<T, ParameterFunctionValueError> {
        if x.is_nan() {
            return Err(ParameterFunctionValueError::nan());
        }
        if x.is_infinite() {
            return Err(ParameterFunctionValueError::infinite());
        }

        let result = self.base.powf(x);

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
    /// For an exponential function f(x) = b^x, the integral is:
    /// ∫₀ˣ b^t dt = (1/ln(b)) · (b^x - 1)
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
    ///
    /// # Special cases:
    /// - If the base is 1, the integral is defined as x (geometric interpretation)
    fn get_integral(&self, x: T) -> Result<T, ParameterFunctionIntegralError> {
        if x.is_nan() {
            return Err(ParameterFunctionValueError::nan().into());
        }
        if x.is_infinite() {
            return Err(ParameterFunctionValueError::infinite().into());
        }

        let ln_base = self.base.ln();

        if ln_base == T::zero() {
            //technically the integral is undefined for base 1, using the geometric interpretation
            //  we can say the integral is just x
            return Ok(x)
        }

        let integral_coefficient = T::one() / ln_base;
        let result = integral_coefficient * (self.base.powf(x) - T::one());

        if result.is_nan() {
            return Err(ParameterFunctionValueError::result_nan().into());
        }
        if result.is_infinite() {
            return Err(ParameterFunctionValueError::result_infinite().into());
        }

        Ok(result)
    }
}

//  _____  _____  ____  _____
// |_   _|| ____|/ ___||_   _|
//   | |  |  _|  \___ \  | |
//   | |  | |___  ___) | | |
//   |_|  |_____||____/  |_|
// ---------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_rejects_zero_base() {
        let result = ExponentialFunction::new(0.0);
        assert!(result.is_err());
    }

    #[test]
    fn test_new_rejects_negative_base() {
        let result = ExponentialFunction::new(-2.0);
        assert!(result.is_err());
    }

    #[test]
    fn test_new_rejects_nan_base() {
        let result = ExponentialFunction::new(f32::NAN);
        assert!(result.is_err());
    }

    #[test]
    fn test_new_rejects_infinite_base() {
        let result = ExponentialFunction::new(f32::INFINITY);
        assert!(result.is_err());
    }

    #[test]
    fn test_get_value_base_e() {
        let exp = ExponentialFunction::default();
        let x = 1.0;
        assert!((exp.get_value(x).unwrap() - std::f32::consts::E).abs() < 1e-5);
    }

    #[test]
    fn test_get_value_custom_base() {
        let exp = ExponentialFunction::new(2.0).unwrap();
        assert_eq!(exp.get_value(3.0).unwrap(), 8.0); // 2^3 = 8
        assert_eq!(exp.get_value(0.0).unwrap(), 1.0); // 2^0 = 1
    }

    #[test]
    fn test_get_value_nan_input() {
        let exp = ExponentialFunction::new(2.0).unwrap();
        assert!(exp.get_value(f32::NAN).is_err());
    }

    #[test]
    fn test_get_value_infinite_input() {
        let exp = ExponentialFunction::new(2.0).unwrap();
        assert!(exp.get_value(f32::INFINITY).is_err());
    }

    #[test]
    fn test_get_integral_base_e() {
        let exp = ExponentialFunction::default();
        let x = 1.0;
        // Integrale di e^x da 0 a 1 è e^1 - e^0 = e - 1
        let expected = std::f32::consts::E - 1.0;
        assert!((exp.get_integral(x).unwrap() - expected).abs() < 1e-5);
    }

    #[test]
    fn test_get_integral_custom_base() {
        let exp = ExponentialFunction::new(2.0).unwrap();
        let x = 3.0;
        // Integrale di 2^x da 0 a 3 è (1/ln(2)) * (2^3 - 1)
        let expected = (1.0 / 2.0_f32.ln()) * (8.0 - 1.0);
        assert!((exp.get_integral(x).unwrap() - expected).abs() < 1e-5);
    }

    #[test]
    fn test_get_integral_nan_input() {
        let exp = ExponentialFunction::new(2.0).unwrap();
        assert!(exp.get_integral(f32::NAN).is_err());
    }

    #[test]
    fn test_get_integral_infinite_input() {
        let exp = ExponentialFunction::new(2.0).unwrap();
        assert!(exp.get_integral(f32::INFINITY).is_err());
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
    use std::f64::consts::E;
    use super::*;
    use divan::Bencher;
    use rand::Rng;

    #[cfg(feature = "f64")]
    fn get_generic_exponential_function() -> ExponentialFunction<f64> {
        let mut rng = rand::thread_rng();
        loop {
            let value = rng.gen_range(0.1..=5.0); // evita 0 e 1
            if (value - 1.0).abs() > f64::EPSILON {
                return ExponentialFunction::new(value).unwrap();
            }
        }
    }

    #[cfg(not(feature = "f64"))]
    fn get_generic_exponential_function() -> ExponentialFunction<f32> {
        let mut rng = rand::thread_rng();
        loop {
            let value = rng.gen_range(0.1..=5.0); // evita 0 e 1
            if (value - 1.0).abs() > f32::EPSILON {
                return ExponentialFunction::new(value).unwrap();
            }
        }
    }

    #[cfg(feature = "f64")]
    fn get_natural_exponential_function() -> ExponentialFunction<f64> {
        ExponentialFunction::new(E).unwrap()
    }

    #[cfg(not(feature = "f64"))]
    fn get_natural_exponential_function() -> ExponentialFunction<f32> {
        ExponentialFunction::new(std::f32::consts::E).unwrap()
    }

    #[cfg(feature = "f64")]
    fn get_normal_exponential_function() -> ExponentialFunction<f64> {
        ExponentialFunction::new(10.0).unwrap()
    }

    #[cfg(not(feature = "f64"))]
    fn get_normal_exponential_function() -> ExponentialFunction<f32> {
        ExponentialFunction::new(10.0).unwrap()
    }

    //natural exponential
    #[divan::bench]
    fn natural_exponential_function_value(bencher: Bencher) {
        let function = get_natural_exponential_function();
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                rng.random_range(-10.0..=10.0)
            })
            .bench_values(|x| {
                function.get_value(x).unwrap()
            });
        }

    #[divan::bench]
    fn natural_exponential_function_integral(bencher: Bencher) {
        let function = get_natural_exponential_function();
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
    fn natural_exponential_function_integral_between(bencher: Bencher) {
        let function = get_natural_exponential_function();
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
    //decimal exponential
    #[divan::bench]
    fn normal_exponential_function_value(bencher: Bencher) {
        let function = get_normal_exponential_function();
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                rng.random_range(-10.0..=10.0)
            })
            .bench_values(|x| {
                function.get_value(x).unwrap()
            });
        }

    #[divan::bench]
    fn normal_exponential_function_integral(bencher: Bencher) {
        let function = get_normal_exponential_function();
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
    fn normal_exponential_function_integral_between(bencher: Bencher) {
        let function = get_normal_exponential_function();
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

    //generic exponential
    #[divan::bench]
    fn generic_exponential_function_value(bencher: Bencher) {
        let function = get_generic_exponential_function();
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                rng.random_range(-10.0..=10.0)
            })
            .bench_values(|x| {
                function.get_value(x).unwrap()
            });
        }

    #[divan::bench]
    fn generic_exponential_function_integral(bencher: Bencher) {
        let function = get_generic_exponential_function();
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
    fn generic_exponential_function_integral_between(bencher: Bencher) {
        let function = get_generic_exponential_function();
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

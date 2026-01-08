//! Constant function implementation.
//!
//! A constant function returns the same value for any input, representing
//! the simplest mathematical function: f(x) = c
//!
//! # Mathematical Properties
//!
//! - **Function**: f(x) = c
//! - **Integral**: ∫ c dx = c·x + C
//! - **Domain**: All real numbers (-∞, +∞)
//! - **Range**: {c}

use num::Float;
use serde::{Serialize, Deserialize};
/* use bevy::reflect::Reflect; */

use crate::ParameterFunctions::{ParameterFunctionCalculation, error_handling::{ParameterFunctionIntegralError, ParameterFunctionValueError}
};

/// A constant function that returns the same value for all inputs.
///
/// Mathematically represents f(x) = c where c is a fixed constant.
///
/// # Examples
///
/// ```ignore
/// let constant = ConstantFunction::new(42.0);
/// assert_eq!(constant.get_value(0.0).unwrap(), 42.0);
/// assert_eq!(constant.get_value(100.0).unwrap(), 42.0);
/// assert_eq!(constant.get_integral(5.0).unwrap(), 210.0); // 42 * 5
/// ```
#[derive(/* Reflect, */ Serialize, Deserialize, Clone)]
pub struct ConstantFunction<T: Float> {
    /// The constant value returned by this function.
    value: T,
}

impl<T: Float> ConstantFunction<T> {
    /// Creates a new constant function with the specified value.
    ///
    /// # Arguments
    ///
    /// * `value` - The constant value to return for all inputs.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let f = ConstantFunction::new(3.14);
    /// ```
    pub fn new(value: T) -> Self {
        Self { value }
    }
}

impl<T: Float> Default for ConstantFunction<T> {
    fn default() -> Self {
        Self { value: T::from(40.0).unwrap() }
    }
}

impl<T: Float> ParameterFunctionCalculation<T> for ConstantFunction<T> {
    /// Returns the constant value, regardless of input.
    ///
    /// # Arguments
    ///
    /// * `x` - The input value (unused, but checked for validity).
    ///
    /// # Returns
    ///
    /// Always returns the constant value, or an error if input is invalid.
    ///
    /// # Errors
    ///
    /// Returns `ParameterFunctionValueError` if:
    /// - The input `x` is NaN
    /// - The input `x` is infinite
    /// - The stored constant value is NaN or infinite
    fn get_value(&self, x: T) -> Result<T, ParameterFunctionValueError> {
        if x.is_nan() {
            return Err(ParameterFunctionValueError::nan());
        }
        if x.is_infinite() {
            return Err(ParameterFunctionValueError::infinite());
        }
        if self.value.is_nan() {
            return Err(ParameterFunctionValueError::result_nan());
        }
        if self.value.is_infinite() {
            return Err(ParameterFunctionValueError::result_infinite());
        }

        Ok(self.value)
    }

    /// Computes the definite integral from 0 to `x`.
    ///
    /// For a constant function f(x) = c, the integral is:
    /// ∫₀ˣ c dt = c·x
    ///
    /// # Arguments
    ///
    /// * `x` - The upper bound of integration.
    ///
    /// # Returns
    ///
    /// The integral value c·x, or an error if computation fails.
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

        let result = self.value * x;

        if result.is_nan() {
            return Err(ParameterFunctionValueError::result_nan().into());
        }
        if result.is_infinite() {
            return Err(ParameterFunctionValueError::result_infinite().into());
        }

        Ok(result)
    }

    fn get_integral_between(&self, x_start: T, x_end: T) -> Result<T, ParameterFunctionIntegralError> {
        if x_start.is_nan() {
            return Err(ParameterFunctionValueError::nan().into());
        }
        if x_start.is_infinite() {
            return Err(ParameterFunctionValueError::infinite().into());
        }

        if x_end.is_nan() {
            return Err(ParameterFunctionValueError::nan().into());
        }
        if x_end.is_infinite() {
            return Err(ParameterFunctionValueError::infinite().into());
        }
        return Ok((x_end - x_start) * self.value);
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
    fn test_new_sets_value() {
        let c = ConstantFunction::new(5.5);
        assert_eq!(c.get_value(0.0).unwrap(), 5.5);
        assert_eq!(c.get_value(100.0).unwrap(), 5.5);
    }

    #[test]
    fn test_default_value() {
        let c = ConstantFunction::default();
        assert_eq!(c.get_value(0.0).unwrap(), 40.0);
    }

    #[test]
    fn test_get_integral() {
        let c = ConstantFunction::new(3.0);
        assert_eq!(c.get_integral(0.0).unwrap(), 0.0);
        assert_eq!(c.get_integral(2.0).unwrap(), 6.0);
        assert_eq!(c.get_integral(-2.0).unwrap(), -6.0);
    }

    #[test]
    fn test_nan_input_value() {
        let c = ConstantFunction::new(5.0);
        assert!(c.get_value(f32::NAN).is_err());
    }

    #[test]
    fn test_infinite_input_value() {
        let c = ConstantFunction::new(5.0);
        assert!(c.get_value(f32::INFINITY).is_err());
    }

    #[test]
    fn test_nan_constant() {
        let c = ConstantFunction::new(f32::NAN);
        assert!(c.get_value(5.0).is_err());
    }

    #[test]
    fn test_nan_input_integral() {
        let c = ConstantFunction::new(3.0);
        assert!(c.get_integral(f32::NAN).is_err());
    }

    #[test]
    fn test_infinite_input_integral() {
        let c = ConstantFunction::new(3.0);
        assert!(c.get_integral(f32::INFINITY).is_err());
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
    fn get_random_function() -> ConstantFunction<f64> {
        let mut rng = rand::thread_rng();
        let value = rng.gen_range(-10_000.0..=10_000.0);
        ConstantFunction::new(value)
    }

    #[cfg(not(feature = "f64"))]
    fn get_random_function() -> ConstantFunction<f32> {
        let mut rng = rand::thread_rng();
        let value = rng.gen_range(-10_000.0..=10_000.0);
        ConstantFunction::new(value)
    }

    #[divan::bench]
    fn constant_function_value(bencher: Bencher) {
        let function = get_random_function();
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
    fn constant_function_integral(bencher: Bencher) {
        let function = get_random_function();
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                rng.random_range(-1_000.0..=1_000.0)
            })
            .bench_values(|x| {
                function.get_integral(x).unwrap()
            });
        }

    #[divan::bench]
    fn constant_function_integral_beetween(bencher: Bencher) {
        let function = get_random_function();
        bencher
            .with_inputs(|| {
                let mut rng_1 = rand::rng();
                let mut rng_2 = rand::rng();
                (rng_1.random_range(-1_000.0..=1_000.0), rng_2.random_range(-1_000.0..=1_000.0))

            })
            .bench_values(|x| {
                function.get_integral_between(x.0, x.1).unwrap()
            });
        }
}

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

use serde::{Serialize, Deserialize};
use bevy::reflect::Reflect;

use crate::demo::Bullets::ParameterFunctions::{
    ParameterFunctionCalculation,
    error_handling::{ParameterFunctionValueError, ParameterFunctionIntegralError}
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
#[derive(Reflect, Serialize, Deserialize, Clone)]
pub struct ConstantFunction {
    /// The constant value returned by this function.
    value: f32,
}

impl ConstantFunction {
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
    pub fn new(value: f32) -> Self {
        Self { value }
    }
}

impl Default for ConstantFunction {
    fn default() -> Self {
        Self { value: 40.0 }
    }
}

impl ParameterFunctionCalculation for ConstantFunction {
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
    fn get_value(&self, x: f32) -> Result<f32, ParameterFunctionValueError> {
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
    fn get_integral(&self, x: f32) -> Result<f32, ParameterFunctionIntegralError> {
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
}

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

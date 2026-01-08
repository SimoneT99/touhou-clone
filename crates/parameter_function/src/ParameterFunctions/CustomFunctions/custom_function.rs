//! Custom function implementation using function pointers.
//!
//! A custom function wraps user-defined function pointers for both
//! value computation and integral calculation.
//!
//! # Characteristics
//!
//! - **Function**: User-defined via function pointer
//! - **Integral**: User-defined via function pointer
//! - **Domain**: Depends on the provided functions
//! - **Range**: Depends on the provided functions
//!
//! # Serialization Note
//!
//! Due to the nature of function pointers, serialization/deserialization
//! will always produce the default value (x² with integral x³/3).
//! Custom functions should be reconstructed programmatically after deserialization.
//!
//! # Safety
//!
//! The user is responsible for ensuring that:
//! - The value and integral functions are mathematically consistent
//! - The integral function is actually the antiderivative of the value function
//! - Both functions handle edge cases appropriately (NaN, infinity, etc.)

use num::Float;
use serde::{Serialize, Deserialize};
use serde::*;
/* use bevy::reflect::Reflect;
use bevy::prelude::ReflectDefault; */
use crate::ParameterFunctions::{ParameterFunctionCalculation, error_handling::{ParameterFunctionValueError, ParameterFunctionIntegralError}};

/// A custom function using function pointers for value and integral calculations.
///
/// This allows for maximum flexibility by accepting arbitrary functions,
/// but requires the user to ensure mathematical consistency.
///
/// # Examples
///
/// ```ignore
/// // Define a quadratic function: f(x) = x²
/// let value_fn = |x: f32| x * x;
/// let integral_fn = |x: f32| (1.0/3.0) * x * x * x;
///
/// let custom = CustomFunctionData::new(value_fn, integral_fn).unwrap();
/// assert_eq!(custom.get_value(3.0).unwrap(), 9.0);
/// ```
///
/// # Serialization Warning
///
/// This type cannot properly serialize/deserialize function pointers.
/// After deserialization, it will always contain the default functions (x² and x³/3).
/// Applications requiring persistence should use the concrete `ParameterFunction` enum instead.
///
/// # Use Cases
///
/// - Quick prototyping with custom mathematical functions
/// - One-off special functions not covered by standard implementations
/// - Testing and experimentation
#[derive(/* Reflect, */ Serialize, Clone)]
/* #[reflect(Default)] */
pub struct CustomFunctionData<T : Float> {
    /// Function pointer for computing f(x)
    #[serde(skip)]
    /* #[reflect(ignore)] */
    value_function : fn(T) -> T,

    /// Function pointer for computing ∫₀ˣ f(t) dt
    #[serde(skip)]
    /* #[reflect(ignore)] */
    integral_function : fn(T) -> T,
}

impl<T: Float> CustomFunctionData<T> {
    /// Creates a new custom function with the specified function pointers.
    ///
    /// # Arguments
    ///
    /// * `value_function` - Function pointer for computing f(x)
    /// * `integral_function` - Function pointer for computing ∫₀ˣ f(t) dt
    ///
    /// # Returns
    ///
    /// A new `CustomFunctionData`, or an error if validation fails.
    ///
    /// # Errors
    ///
    /// Currently always returns `Ok`. This signature is kept for consistency
    /// with other function constructors and future validation needs.
    ///
    /// # User Responsibility
    ///
    /// The caller must ensure:
    /// - `integral_function` is the antiderivative of `value_function`
    /// - Both functions handle edge cases appropriately
    /// - Both functions are deterministic and thread-safe
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let f = CustomFunctionData::new(
    ///     |x| 2.0 * x,           // f(x) = 2x
    ///     |x| x * x              // ∫ 2x dx = x²
    /// ).unwrap();
    /// ```
    pub fn new(value_function: fn(T) -> T, integral_function: fn(T) -> T) -> Result<Self, ParameterFunctionValueError> {
        Ok(Self {
            value_function,
            integral_function,
        })
    }
}

impl<T: Float> Default for CustomFunctionData<T> {
    fn default() -> Self {
        Self {
            value_function: |x: T| x * x,
            integral_function: |x: T| (T::from(1.0).unwrap() / T::from(3.0).unwrap()) * x * x * x,
        }
    }
}

impl<T: Float> ParameterFunctionCalculation<T> for CustomFunctionData<T> {
    /// Evaluates the custom function at the given point.
    ///
    /// Delegates to the user-provided value function pointer.
    ///
    /// # Arguments
    ///
    /// * `x` - The input value.
    ///
    /// # Returns
    ///
    /// The value computed by the custom function, or an error if the result is invalid.
    ///
    /// # Errors
    ///
    /// Returns `ParameterFunctionValueError` if:
    /// - The input `x` is NaN or infinite
    /// - The result is NaN or infinite
    ///
    /// # Note
    ///
    /// The function does not validate domain violations specific to your custom function.
    /// It only checks for NaN and infinity in inputs and outputs.
    fn get_value(&self, x: T) -> Result<T, ParameterFunctionValueError> {
        if x.is_nan() {
            return Err(ParameterFunctionValueError::nan());
        }
        if x.is_infinite() {
            return Err(ParameterFunctionValueError::infinite());
        }

        let result = (self.value_function)(x);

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
    /// Delegates to the user-provided integral function pointer.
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
    /// # Note
    ///
    /// The user is responsible for ensuring the integral function is
    /// the correct antiderivative of the value function.
    fn get_integral(&self, x: T) -> Result<T, ParameterFunctionIntegralError> {
        if x.is_nan() {
            return Err(ParameterFunctionValueError::nan().into());
        }
        if x.is_infinite() {
            return Err(ParameterFunctionValueError::infinite().into());
        }

        let result = (self.integral_function)(x);

        if result.is_nan() {
            return Err(ParameterFunctionValueError::result_nan().into());
        }
        if result.is_infinite() {
            return Err(ParameterFunctionValueError::result_infinite().into());
        }

        Ok(result)
    }
}

impl<'de, T: Float> Deserialize<'de> for CustomFunctionData<T> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        // Ricostruisci con il valore di default
        let _ = deserializer.deserialize_unit_struct("CustomFunctionData", serde::de::IgnoredAny)?;
        Ok(CustomFunctionData::default())
    }
}
/*
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_with_linear_function() {
        let result = CustomFunctionData::new(
            |x| 2.0 * x,
            |x| x * x
        );
        assert!(result.is_ok());
    }

    #[test]
    fn test_default_quadratic() {
        let f = CustomFunctionData::default();
        // f(x) = x², so f(3) = 9
        assert!((f.get_value(3.0).unwrap() - 9.0).abs() < 1e-6);
    }

    #[test]
    fn test_default_integral() {
        let f = CustomFunctionData::default();
        // ∫₀³ x² dx = x³/3 = 27/3 = 9
        assert!((f.get_integral(3.0).unwrap() - 9.0).abs() < 1e-5);
    }

    #[test]
    fn test_custom_linear_function() {
        let f = CustomFunctionData::new(
            |x| 2.0 * x + 1.0,          // f(x) = 2x + 1
            |x| x * x + x               // ∫ (2x + 1) dx = x² + x
        ).unwrap();

        assert!((f.get_value(2.0).unwrap() - 5.0).abs() < 1e-6);
        assert!((f.get_integral(2.0).unwrap() - 6.0).abs() < 1e-5);
    }

    #[test]
    fn test_get_value_nan_input() {
        let f = CustomFunctionData::default();
        assert!(f.get_value(f32::NAN).is_err());
    }

    #[test]
    fn test_get_value_infinite_input() {
        let f = CustomFunctionData::default();
        assert!(f.get_value(f32::INFINITY).is_err());
    }

    #[test]
    fn test_get_integral_nan_input() {
        let f = CustomFunctionData::default();
        assert!(f.get_integral(f32::NAN).is_err());
    }

    #[test]
    fn test_get_integral_infinite_input() {
        let f = CustomFunctionData::default();
        assert!(f.get_integral(f32::INFINITY).is_err());
    }

    #[test]
    fn test_function_returning_nan() {
        let f = CustomFunctionData::new(
            |_| f32::NAN,
            |x| x
        ).unwrap();

        assert!(f.get_value(1.0).is_err());
    }

    #[test]
    fn test_integral_returning_nan() {
        let f = CustomFunctionData::new(
            |x| x,
            |_| f32::NAN
        ).unwrap();

        assert!(f.get_integral(1.0).is_err());
    }

    #[test]
    fn test_serialization_roundtrip() {
        let f = CustomFunctionData::new(
            |x| 5.0 * x,
            |x| 2.5 * x * x
        ).unwrap();

        // Serialize
        let serialized = serde_json::to_string(&f).unwrap();

        // Deserialize - should return default (x² and x³/3)
        let deserialized: CustomFunctionData = serde_json::from_str(&serialized).unwrap();

        // After deserialization, should use default quadratic
        assert!((deserialized.get_value(3.0).unwrap() - 9.0).abs() < 1e-6);
    }
}
 */

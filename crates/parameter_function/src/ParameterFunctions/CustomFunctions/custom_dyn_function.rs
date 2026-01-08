//! Custom dynamic function implementation.
//!
//! A custom dynamic function wraps any type implementing `ParameterFunctionCalculation`
//! as a trait object, allowing for runtime polymorphism.
//!
//! # Characteristics
//!
//! - **Function**: Depends on the wrapped implementation
//! - **Integral**: Depends on the wrapped implementation
//! - **Domain**: Depends on the wrapped implementation
//! - **Range**: Depends on the wrapped implementation
//!
//! # Serialization Note
//!
//! Due to the dynamic nature of this function, serialization/deserialization is not supported.
//! After deserialization, it will always contain a default `ConstantFunction`.

use num::Float;
use serde::{Serialize, Deserialize};
use serde::*;

use crate::ParameterFunctions::BaseFunctions::ConstantFunction;
use crate::ParameterFunctions::ParameterFunctionCalculation;
use crate::ParameterFunctions::error_handling::{ParameterFunctionIntegralError, ParameterFunctionValueError};


/// A custom dynamic function that wraps any parameter function implementation.
///
/// This allows for runtime polymorphism by accepting any type that implements
/// `ParameterFunctionCalculation` as a boxed trait object.
///
/// # Examples
///
/// ```ignore
/// let inner = Box::new(LinearFunction::new(2.0, 1.0));
/// let custom = CustomDynFunctionData::new(inner).unwrap();
/// ```
///
/// # Serialization Warning
///
/// This type cannot properly serialize/deserialize the inner function.
/// After deserialization, it will always contain a default `ConstantFunction`.
/// Applications requiring persistence should use the concrete `ParameterFunction` enum instead.
///
/// # Use Cases
///
/// - Runtime function composition
/// - Plugin systems requiring dynamic function registration
/// - Prototyping with custom function implementations
#[derive(/* Reflect, */ Clone)]
/* #[reflect(Default)] */
pub struct CustomDynFunctionData<T : Float + Send + Sync> {

    /// The function to be used for calculations
    /// It needs to be a boxed trait object implementing ParameterFunctionCalculation
    /// Also, it needs to be Send + Sync to be used in Bevy's ECS
    ///
    /// NOTE: Serialization and deserialization is not supported for this field
    /* #[reflect(ignore)] */
    function : Box<dyn ParameterFunctionCalculation<T> + Send + Sync>,
}

impl<T: Float + Send + Sync> CustomDynFunctionData<T> {
    /// Creates a new custom dynamic function wrapping the provided implementation.
    ///
    /// # Arguments
    ///
    /// * `function` - A boxed trait object implementing `ParameterFunctionCalculation`
    ///
    /// # Returns
    ///
    /// A new `CustomDynFunctionData`, or an error if the function is invalid.
    ///
    /// # Errors
    ///
    /// Currently always returns `Ok`. This signature is kept for consistency
    /// with other function constructors and future validation needs.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let f = Box::new(LinearFunction::new(2.0, 1.0));
    /// let custom = CustomDynFunctionData::new(f).unwrap();
    /// ```
    pub fn new(function: Box<dyn ParameterFunctionCalculation<T> + Send + Sync>) -> Result<Self, ParameterFunctionValueError> {
        Ok(Self {
            function,
        })
    }
}

impl<T: Float + Send + Sync> Default for CustomDynFunctionData<T> {
    fn default() -> Self {
        let default_function =
            Box::new(ConstantFunction::default());
        Self {
            function: default_function,
        }
    }
}


impl<T: Float + Send + Sync> ParameterFunctionCalculation<T> for CustomDynFunctionData<T> {
    /// Evaluates the wrapped function at the given point.
    ///
    /// Delegates to the inner function's implementation.
    ///
    /// # Arguments
    ///
    /// * `x` - The input value.
    ///
    /// # Returns
    ///
    /// The value of the inner function, or an error if evaluation fails.
    ///
    /// # Errors
    ///
    /// Returns any error produced by the inner function's `get_value` method.
    fn get_value(&self, x: T) -> Result<T, ParameterFunctionValueError> {
        self.function.get_value(x)
    }

    /// Computes the definite integral from 0 to `x`.
    ///
    /// Delegates to the inner function's implementation.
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
    /// Returns any error produced by the inner function's `get_integral` method.
    fn get_integral(&self, x: T) -> Result<T, ParameterFunctionIntegralError> {
        self.function.get_integral(x)
    }

    fn get_integral_between(&self, x_start: T, x_end: T) -> Result<T, ParameterFunctionIntegralError> {
        self.function.get_integral_between(x_start, x_end)
    }
}

// Implementazione manuale di Serialize/Deserialize che ignora il campo
impl<T: Float + Send + Sync> Serialize for CustomDynFunctionData<T> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_unit_struct("CustomDynFunctionData")
    }
}

impl<'de, T: Float + Send + Sync> Deserialize<'de> for CustomDynFunctionData<T> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        // Ricostruisci con il valore di default
        let _ = deserializer.deserialize_unit_struct("CustomDynFunctionData", serde::de::IgnoredAny)?;
        Ok(CustomDynFunctionData::default())
    }
}

impl<T: Float> Clone for Box<dyn ParameterFunctionCalculation<T> + Send + Sync> {
    fn clone(&self) -> Self {
        self.clone()
    }
}
/*
#[cfg(test)]
mod tests {
    use super::*;
    use crate::ParameterFunctions::BaseFunctions::linear_function::LinearFunction;

    #[test]
    fn test_new_with_linear_function() {
        let linear = Box::new(LinearFunction::new(2.0, 1.0));
        let custom = CustomDynFunctionData::new(linear);
        assert!(custom.is_ok());
    }

    #[test]
    fn test_get_value_delegates_to_inner() {
        let linear = Box::new(LinearFunction::new(2.0, 1.0));
        let custom = CustomDynFunctionData::new(linear).unwrap();
        // f(x) = 2x + 1, so f(3) = 7
        assert!((custom.get_value(3.0).unwrap() - 7.0).abs() < 1e-6);
    }

    #[test]
    fn test_get_integral_delegates_to_inner() {
        let linear = Box::new(LinearFunction::new(2.0, 1.0));
        let custom = CustomDynFunctionData::new(linear).unwrap();
        // Integral of 2x + 1 from 0 to 2: [x² + x] = 4 + 2 = 6
        assert!((custom.get_integral(2.0).unwrap() - 6.0).abs() < 1e-5);
    }

    #[test]
    fn test_default_uses_constant_function() {
        let custom = CustomDynFunctionData::default();
        // Default ConstantFunction returns 0.0
        assert!((custom.get_value(5.0).unwrap() - 0.0).abs() < 1e-6);
    }

    #[test]
    fn test_serialization_roundtrip() {
        let linear = Box::new(LinearFunction::new(2.0, 1.0));
        let custom = CustomDynFunctionData::new(linear).unwrap();

        // Serialize
        let serialized = serde_json::to_string(&custom).unwrap();

        // Deserialize - should return default (ConstantFunction)
        let deserialized: CustomDynFunctionData = serde_json::from_str(&serialized).unwrap();

        // After deserialization, it should be the default constant function
        assert!((deserialized.get_value(5.0).unwrap() - 0.0).abs() < 1e-6);
    }
}
 */

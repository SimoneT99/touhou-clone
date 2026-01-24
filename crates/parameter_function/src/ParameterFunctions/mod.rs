//! Parameter functions for bullet movement calculations.
//!
//! This module provides a flexible system for defining mathematical functions
//! that can be used to control parametric behavior. Functions can be composed,
//! clamped, and customized to create complex movement patterns.
//!
//! # Examples
//!
//! ```ignore
//! use ParameterFunction;
//!
//! let constant = ParameterFunction::from_constant(5.0);
//! let value = constant.get_value(10.0); // Returns 5.0
//! ```

use num::Float;
use serde::{Serialize, Deserialize};
//use bevy::reflect::Reflect;

pub mod BaseFunctions;
use BaseFunctions::*;

pub mod CustomFunctions;
use CustomFunctions::*;

pub mod CompositeFunctions;
use CompositeFunctions::*;

pub mod error_handling;
use error_handling::*;

pub mod builder;

/// Trait for parameter functions used in bullet movement calculations.
///
/// Implementors provide both function evaluation and integral computation,
/// which are essential for calculating positions and velocities in physics simulations.
///
/// # Mathematical Background
///
/// The integral methods support calculating cumulative effects over time intervals,
/// which is crucial for accurate motion calculations, avoiding drifting due to incorrect handling of
/// speed rate changes.
///
/// # Error Handling
///
/// All methods return `Result` types to handle edge cases such as:
/// - NaN or infinite input values
/// - Domain violations (e.g., negative values for logarithms)
/// - Undefined integrals or discontinuities
pub trait ParameterFunctionCalculation<T: Float> {
    /// Evaluates the function at the given input `x`.
    ///
    /// # Arguments
    ///
    /// * `x` - The input value, typically representing time or distance.
    ///
    /// # Returns
    ///
    /// The function value at point `x`, or an error if the computation fails.
    ///
    /// # Errors
    ///
    /// Returns `ParameterFunctionValueError` if:
    /// - The input `x` is NaN or infinite
    /// - The input is outside the function's valid domain
    /// - The calculation results in NaN or infinity
    fn get_value(&self, x: T) -> Result<T, ParameterFunctionValueError>;

    /// Computes the definite integral of the function from 0 to `x`.
    ///
    /// # Arguments
    ///
    /// * `x` - The upper bound of integration (lower bound is always 0).
    ///
    /// # Returns
    ///
    /// The integral value ∫₀ˣ f(t) dt, or an error if the integral is undefined.
    ///
    /// # Errors
    ///
    /// Returns `ParameterFunctionIntegralError` if:
    /// - The function is not integrable in the interval [0, x]
    /// - The integral has infinite discontinuities
    /// - Value calculation errors occur during integration
    fn get_integral(&self, x: T) -> Result<T, ParameterFunctionIntegralError>;

    /// Computes the definite integral of the function from `x_start` to `x_end`.
    ///
    /// This method has a default implementation using the fundamental theorem of calculus:
    /// ∫_{x_start}^{x_end} f(t) dt = F(x_end) - F(x_start)
    ///
    /// # Arguments
    ///
    /// * `x_start` - The lower bound of integration.
    /// * `x_end` - The upper bound of integration.
    ///
    /// # Returns
    ///
    /// The integral value ∫_{x_start}^{x_end} f(t) dt, or an error if the integral
    /// is undefined at either boundary.
    ///
    /// # Errors
    ///
    /// Returns `ParameterFunctionIntegralError` if:
    /// - The integral is undefined at `x_start` or `x_end`
    /// - The function has discontinuities in the interval [x_start, x_end]
    fn get_integral_between(&self, x_start: T, x_end: T) -> Result<T, ParameterFunctionIntegralError> {
        Ok(self.get_integral(x_end)? - self.get_integral(x_start)?)
    }
}

/// Enumeration of all available parameter function types.
///
/// This enum serves as a type-safe wrapper around different function implementations,
/// allowing for serialization and dynamic dispatch.
///
/// # Variants
///
/// * `BASE_FUNCTION` - Simple mathematical functions (constant, linear, polynomial) in "normal" form.
/// * `PARAMETRIC_FUNCTION` - Parametric transformation of basic function.
/// * `CLAMPED_FUNCTION` - Functions with domain restrictions.
/// * `CUSTOM` - User-defined functions with first order functions as parameters.
/// * `CUSTOM_DYN` - User-defined functions using trait objects (ParameterFunctionCalculation).
#[derive(/* Reflect,  */Serialize, Deserialize, Clone)]
pub enum ParameterFunction<T : Float> {
    /// Basic mathematical functions (constant, linear, polynomial, etc.).
    BASE_FUNCTION(BaseFunction<T>),

    /// Parametric functions for function transformation.
    PARAMETRIC_FUNCTION(ParametricFunction<T>),

    /// Function wrapper that clamps input values to a specific range.
    ///
    /// Note: May have performance implications - consider profiling in hot paths.
    CLAMPED_FUNCTION(ClampedFunctionData<T>),

    /// Custom function with first order functions as parameters.
    CUSTOM(CustomFunctionData<T>),

    /// Custom function trait objects (ParameterFunctionCalculation).
    CUSTOM_DYN //(CustomDynFunctionData<T>), FIXME: Suport issue
}

impl<T : Float> Default for ParameterFunction<T> {
    fn default() -> Self {
        ParameterFunction::BASE_FUNCTION(BaseFunction::default())
    }
}

impl<T: Float> ParameterFunction<T> {
    /// Creates a constant function that always returns the same value.
    ///
    /// # Arguments
    ///
    /// * `value` - The constant value to return.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let f = ParameterFunction::from_constant(42.0);
    /// assert_eq!(f.get_value(100.0).unwrap(), 42.0);
    /// ```
    pub fn from_constant(value: T) -> Self {
        ParameterFunction::BASE_FUNCTION(BaseFunction::Constant(ConstantFunction::new(value)))
    }
}

impl<T: Float> ParameterFunctionCalculation<T> for ParameterFunction<T> {
    fn get_value(&self, x: T) -> Result<T, ParameterFunctionValueError> {
        match self {
            ParameterFunction::BASE_FUNCTION(data) => data.get_value(x),
            ParameterFunction::PARAMETRIC_FUNCTION(data) => data.get_value(x),
            ParameterFunction::CLAMPED_FUNCTION(data) => data.get_value(x),
            ParameterFunction::CUSTOM(data) => data.get_value(x),
            ParameterFunction::CUSTOM_DYN => panic!("CustomDynFunction is not yet supported"), //data.get_value(x),
        }
    }

    fn get_integral(&self, x: T) -> Result<T, ParameterFunctionIntegralError> {
        match self {
            ParameterFunction::BASE_FUNCTION(data) => data.get_integral(x),
            ParameterFunction::PARAMETRIC_FUNCTION(data) => data.get_integral(x),
            ParameterFunction::CLAMPED_FUNCTION(data) => data.get_integral(x),
            ParameterFunction::CUSTOM(data) => data.get_integral(x),
            ParameterFunction::CUSTOM_DYN => panic!("CustomDynFunction is not yet supported"), //data.get_integral(x),
        }
    }
}

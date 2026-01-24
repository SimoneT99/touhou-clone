//! Base mathematical functions for parameter calculations.
//!
//! This module provides fundamental mathematical function types that serve as
//! building blocks for more complex parameter functions. Each base function
//! implements both evaluation and analytical integration.
//!
//! # Available Functions
//!
//! - **Constant**: Returns a fixed value regardless of input
//! - **Polynomial**: General polynomial functions in base form (x^n)
//! - **Exponential**: Exponential growth/decay functions (b^(x))
//! - **Trigonometric**: Sine, cosine, and tangent functions and relative inverse functions
//! - **Logarithmic**: Logarthmic functions with configurable bases
//! - **Logistic**: Sigmoid function
//!
//! # Examples
//!
//! ```ignore
//! use BaseFunction;
//!
//! let constant = BaseFunction::Constant(ConstantFunction::new(5.0));
//! let value = constant.get_value(10.0).unwrap(); // Returns 5.0
//! ```

use num::Float;
/* use bevy::reflect::Reflect; */
use serde::{Serialize, Deserialize};

mod polinomial_function;
pub use polinomial_function::PolinomialFunction;

mod exponential_function;
pub use exponential_function::ExponentialFunction;

mod trigonometric_functions;
pub use trigonometric_functions::TrigonometricFunction;

mod logarithmic_function;
pub use logarithmic_function::LogarithmicFunction;

mod logistic_function;
pub use logistic_function::LogisticFunction;

mod constant_function;
pub use constant_function::ConstantFunction;

mod parametric_function;
pub use parametric_function::{BaseFunctionParameters, ParametricFunction};

use crate::ParameterFunctions::{
    ParameterFunctionCalculation,
    error_handling::{ParameterFunctionValueError, ParameterFunctionIntegralError}
};

/// Enumeration of fundamental mathematical function types.
///
/// This enum represents the base mathematical functions that can be used
/// in parameter calculations. Each variant wraps a specific function type
/// with its own parameters and behavior.
///
/// # Serialization
///
/// All variants are serializable, allowing for easy configuration and storage
/// of function definitions.
///
/// # Examples
///
/// ```ignore
/// let linear = BaseFunction::Polinomial(PolinomialFunction::linear(2.0, 3.0));
/// let constant = BaseFunction::Constant(ConstantFunction::new(42.0));
/// ```
#[derive(/* Reflect, */ Serialize, Deserialize, Clone)]
pub enum BaseFunction<T : Float>{
    /// A constant function that returns the same value for all inputs.
    Constant(ConstantFunction<T>),

    /// A polynomial function in base form with configurable degree.
    Polinomial(PolinomialFunction<T>),

    /// An exponential function with configurable base.
    Exponential(ExponentialFunction<T>),

    /// Trigonometric functions (sin, cos, tan) and their inverse functions.
    Trigonometric(TrigonometricFunction<T>),

    /// Logarithmic functions for diminishing growth patterns.
    Logarithmic(LogarithmicFunction<T>),

    /// Logistic function (Sigmoid).
    Logistic(LogisticFunction<T>),
}

impl<T: Float> Default for BaseFunction<T> {
    fn default() -> Self {
        BaseFunction::Polinomial(PolinomialFunction::default())
    }
}

impl<T: Float> ParameterFunctionCalculation<T> for BaseFunction<T> {
    /// Evaluates the base function at the given point.
    ///
    /// Delegates to the specific function implementation based on the variant.
    ///
    /// # Arguments
    ///
    /// * `x` - The input value for function evaluation.
    ///
    /// # Returns
    ///
    /// The function value at point `x`, or an error if evaluation fails.
    ///
    /// # Errors
    ///
    /// Returns `ParameterFunctionValueError` if:
    /// - The specific function's domain is violated
    /// - The input or result is NaN or infinite
    fn get_value(&self, x: T) -> Result<T, ParameterFunctionValueError> {
        match self {
            BaseFunction::Constant(constant_function) => constant_function.get_value(x),
            BaseFunction::Polinomial(func) => func.get_value(x),
            BaseFunction::Exponential(func) => func.get_value(x),
            BaseFunction::Trigonometric(func) => func.get_value(x),
            BaseFunction::Logarithmic(logarithmic_function) => logarithmic_function.get_value(x),
            BaseFunction::Logistic(logistic_function) => logistic_function.get_value(x),
        }
    }

    /// Computes the definite integral from 0 to `x`.
    ///
    /// Delegates to the specific function's analytical integration implementation.
    ///
    /// # Arguments
    ///
    /// * `x` - The upper bound of integration.
    ///
    /// # Returns
    ///
    /// The integral value ∫₀ˣ f(t) dt, or an error if integration fails.
    ///
    /// # Errors
    ///
    /// Returns `ParameterFunctionIntegralError` if:
    /// - The integral is undefined for the specific function
    /// - Integration encounters domain violations
    fn get_integral(&self, x: T) -> Result<T, ParameterFunctionIntegralError> {
        match self {
            BaseFunction::Constant(constant_function) => constant_function.get_integral(x),
            BaseFunction::Polinomial(func) => func.get_integral(x),
            BaseFunction::Exponential(func) => func.get_integral(x),
            BaseFunction::Trigonometric(func) => func.get_integral(x),
            BaseFunction::Logarithmic(logarithmic_function) => logarithmic_function.get_integral(x),
            BaseFunction::Logistic(logistic_function) => logistic_function.get_integral(x),
        }
    }
}


//! Error types for parameter function calculations.
//!
//! This module defines error types that can occur during function evaluation
//! and integration, providing detailed context for debugging and error handling.

use std::fmt;

/// Errors that can occur during function value calculation.
///
/// These errors represent violations of the function's mathematical domain
/// or invalid input values that prevent proper computation.
#[derive(Debug, Clone, PartialEq)]
pub enum ParameterFunctionValueError {
    /// The input value is outside the valid domain of the function.
    ///
    /// # Examples
    ///
    /// - Negative values for logarithmic functions
    /// - Values outside clamped range boundaries
    /// - NaN or infinite values where finite values are required
    DomainViolation(String),

    /// The computation resulted in an invalid value (NaN or infinity).
    InvalidResult(String),
}

/// Errors that can occur during integral calculation.
///
/// These errors indicate that the integral cannot be computed, either because
/// it's mathematically undefined or because the implementation doesn't support it.
#[derive(Debug, Clone, PartialEq)]
pub enum ParameterFunctionIntegralError {
    /// The integral is undefined for the given function or range.
    ///
    /// # Examples
    ///
    /// - Integrals with infinite discontinuities
    /// - Non-integrable custom functions
    UndefinedIntegral(String),

    /// Error propagated from value calculation during integration.
    ValueCalculationError(ParameterFunctionValueError),
}


impl fmt::Display for ParameterFunctionValueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParameterFunctionValueError::DomainViolation(msg) => write!(f, "Domain violation: {}", msg),
            ParameterFunctionValueError::InvalidResult(_) => write!(f, "Invalid result: calculation resulted in NaN or infinity"),
        }
    }
}


impl fmt::Display for ParameterFunctionIntegralError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParameterFunctionIntegralError::UndefinedIntegral(msg) => {
                write!(f, "Undefined integral: {}", msg)
            }
            ParameterFunctionIntegralError::ValueCalculationError(err) => {
                write!(f, "Value calculation error during integration: {}", err)
            }
        }
    }
}

impl ParameterFunctionValueError {
    /// Creates a domain violation error for NaN values.
    pub fn nan() -> Self {
        ParameterFunctionValueError::DomainViolation("Input value is NaN".to_string())
    }

    /// Creates a domain violation error for infinite values.
    pub fn infinite() -> Self {
        ParameterFunctionValueError::DomainViolation("Input value is infinite".to_string())
    }

    /// Creates an invalid result error for NaN results.
    pub fn result_nan() -> Self {
        ParameterFunctionValueError::InvalidResult("Calculation resulted in NaN".to_string())
    }

    /// Creates an invalid result error for infinite results.
    pub fn result_infinite() -> Self {
        ParameterFunctionValueError::InvalidResult("Calculation resulted in infinity".to_string())
    }
}

impl std::error::Error for ParameterFunctionValueError {}
impl std::error::Error for ParameterFunctionIntegralError {}

/// Automatic conversion from value error to integral error.
///
/// This allows using the `?` operator to propagate value errors during integration.
impl From<ParameterFunctionValueError> for ParameterFunctionIntegralError {
    fn from(err: ParameterFunctionValueError) -> Self {
        ParameterFunctionIntegralError::ValueCalculationError(err)
    }
}

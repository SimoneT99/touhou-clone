//! Polynomial function implementation.
//!
//! A polynomial function in base form represents power functions
//! with a single term: f(x) = x^n
//!
//! # Mathematical Properties
//!
//! - **Function**: f(x) = x^n where n is an integer
//! - **Integral**: ∫ x^n dx = x^(n+1)/(n+1) + C (for n ≠ -1)
//! - **Domain**: All real numbers for n ≥ 0; non-zero reals for n < 0
//! - **Range**: Depends on the degree n
//!
//! # Special Cases
//!
//! - When n = 0: constant function f(x) = 1
//! - When n = 1: identity function f(x) = x
//! - When n = 2: quadratic function f(x) = x²
//! - When n < 0: reciprocal power function (undefined at x = 0)

use serde::{Serialize, Deserialize};
use bevy::reflect::Reflect;

use crate::demo::Bullets::ParameterFunctions::{
    ParameterFunctionCalculation,
    error_handling::{ParameterFunctionValueError, ParameterFunctionIntegralError}
};

/// A polynomial function in base form with a single term.
///
/// Mathematically represents f(x) = x^n where n is the degree (grade).
///
/// # Examples
///
/// ```ignore
/// let linear = PolinomialFunction::new(1).unwrap();     // f(x) = x
/// let quadratic = PolinomialFunction::new(2).unwrap();  // f(x) = x²
/// let cubic = PolinomialFunction::new(3).unwrap();      // f(x) = x³
/// ```
#[derive(Reflect, Serialize, Deserialize, Clone)]
pub struct PolinomialFunction{
    /// The degree (exponent) of the polynomial. Can be negative.
    grade : i32,
}

impl PolinomialFunction {
    /// Creates a new polynomial function with the specified degree.
    ///
    /// # Arguments
    ///
    /// * `grade` - The degree (exponent) of the polynomial.
    ///
    /// # Returns
    ///
    /// A new `PolinomialFunction`, or an error if the grade would cause
    /// mathematical issues.
    ///
    /// # Errors
    ///
    /// Returns `ParameterFunctionValueError::DomainViolation` if:
    /// - `grade` is -1 (integral would be undefined)
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let poly = PolinomialFunction::new(3).unwrap();
    /// assert_eq!(poly.get_value(2.0).unwrap(), 8.0); // 2³ = 8
    /// ```
    pub fn new(grade: i32) -> Result<Self, ParameterFunctionValueError> {
        Ok(Self { grade })
    }
}

impl Default for PolinomialFunction {
    fn default() -> Self {
        Self {
            grade: 1,
        }
    }
}

impl ParameterFunctionCalculation for PolinomialFunction {
    /// Evaluates the polynomial function at the given point.
    ///
    /// Computes x^n where n is the grade.
    ///
    /// # Arguments
    ///
    /// * `x` - The input value.
    ///
    /// # Returns
    ///
    /// The value x^n, or an error if computation fails.
    ///
    /// # Errors
    ///
    /// Returns `ParameterFunctionValueError` if:
    /// - The input `x` is NaN or infinite
    /// - The input `x` is 0 and grade is negative (division by zero)
    /// - The result is NaN or infinite
    fn get_value(&self, x: f32) -> Result<f32, ParameterFunctionValueError> {
        if x.is_nan() {
            return Err(ParameterFunctionValueError::nan());
        }
        if x.is_infinite() {
            return Err(ParameterFunctionValueError::infinite());
        }

        if self.grade < 0 && x == 0.0 {
            return Err(ParameterFunctionValueError::DomainViolation(
                format!("Cannot evaluate x^{} at x = 0 (division by zero)", self.grade)
            ));
        }

        let result = x.powi(self.grade);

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
    /// For a polynomial function f(x) = x^n, the integral is:
    /// ∫₀ˣ t^n dt = x^(n+1)/(n+1)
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
    /// - The grade is -1 (integral would be ln(x), use LogarithmicFunction instead)
    /// - For negative grades with interval containing 0, the integral is improper
    /// - The result is NaN or infinite
    ///
    /// Note: You can still compute the integral from a to b if 0 is not in (a, b) using the integrtal between method.
    fn get_integral(&self, x: f32) -> Result<f32, ParameterFunctionIntegralError> {
        if x.is_nan() {
            return Err(ParameterFunctionValueError::nan().into());
        }
        if x.is_infinite() {
            return Err(ParameterFunctionValueError::infinite().into());
        }

        if self.grade == -1 {
            return Err(ParameterFunctionIntegralError::UndefinedIntegral(
                "Integral of x^(-1) is ln(x), use LogarithmicFunction instead".to_string()
            ));
        }

        // For negative grades, the integral from 0 is improper and diverges
        if self.grade < -1 && x.signum() != 0.0 {
            return Err(ParameterFunctionIntegralError::UndefinedIntegral(
                format!("Integral of x^{} from 0 is improper (diverges)", self.grade)
            ));
        }

        let result = x.powi(self.grade + 1) / ((self.grade + 1) as f32);

        if result.is_nan() {
            return Err(ParameterFunctionValueError::result_nan().into());
        }
        if result.is_infinite() {
            return Err(ParameterFunctionValueError::result_infinite().into());
        }

        Ok(result)
    }


    /// Computes the definite integral from `a` to `b`.
    ///
    /// For a polynomial function f(x) = x^n, the integral is:
    /// ∫ₐᵇ t^n dt = [t^(n+1)/(n+1)]ₐᵇ = b^(n+1)/(n+1) - a^(n+1)/(n+1)
    ///
    /// Special case for n = -1:
    /// ∫ₐᵇ t^(-1) dt = ln(b) - ln(a) = ln(b/a)
    ///
    /// # Arguments
    ///
    /// * `a` - The lower bound of integration.
    /// * `b` - The upper bound of integration.
    ///
    /// # Returns
    ///
    /// The integral value, or an error if computation fails.
    ///
    /// # Errors
    ///
    /// Returns `ParameterFunctionIntegralError` if:
    /// - Either `a` or `b` is NaN or infinite
    /// - For grade = -1: if `a` and `b` have different signs or either is 0
    /// - For negative grades (n < -1): if 0 is in the interval (a, b)
    /// - For negative grades: if either `a` or `b` is 0
    /// - The result is NaN or infinite
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let poly = PolinomialFunction::new(2).unwrap();
    /// // ∫₁³ x² dx = [x³/3]₁³ = 27/3 - 1/3 = 26/3
    /// assert_eq!(poly.get_integral_between(1.0, 3.0).unwrap(), 26.0/3.0);
    /// ```
    fn get_integral_between(&self, a: f32, b: f32) -> Result<f32, ParameterFunctionIntegralError> {
        // Input validation
        if a.is_nan() || b.is_nan() {
            return Err(ParameterFunctionValueError::nan().into());
        }
        if a.is_infinite() || b.is_infinite() {
            return Err(ParameterFunctionValueError::infinite().into());
        }

        // Special case: grade = -1 (logarithmic integral)
        if self.grade == -1 {
            // Check if 0 is in the interval or if endpoints are 0
            if a == 0.0 || b == 0.0 {
                return Err(ParameterFunctionIntegralError::UndefinedIntegral(
                    "Integral of x^(-1) is undefined at x = 0".to_string()
                ));
            }
            
            // Check if a and b have different signs (0 is in the interval)
            if a.signum() != b.signum() {
                return Err(ParameterFunctionIntegralError::UndefinedIntegral(
                    "Integral of x^(-1) across x = 0 is improper (diverges)".to_string()
                ));
            }

            // ln(b) - ln(a) = ln(b/a)
            let result = b.abs().ln() - a.abs().ln();
            
            if result.is_nan() {
                return Err(ParameterFunctionValueError::result_nan().into());
            }
            if result.is_infinite() {
                return Err(ParameterFunctionValueError::result_infinite().into());
            }

            return Ok(result);
        }

        // For negative grades, check if 0 is at an endpoint
        if self.grade < 0 && (a == 0.0 || b == 0.0) {
            return Err(ParameterFunctionIntegralError::UndefinedIntegral(
                format!("Integral of x^{} is undefined at x = 0", self.grade)
            ));
        }

        // For negative grades, check if 0 is in the open interval (a, b)
        if self.grade < -1 {
            let min = a.min(b);
            let max = a.max(b);
            if min < 0.0 && max > 0.0 {
                return Err(ParameterFunctionIntegralError::UndefinedIntegral(
                    format!("Integral of x^{} across x = 0 is improper (diverges)", self.grade)
                ));
            }
        }

        // Standard case: F(b) - F(a) where F(x) = x^(n+1)/(n+1)
        let exponent = self.grade + 1;
        let divisor = exponent as f32;
        
        let antiderivative_b = b.powi(exponent) / divisor;
        let antiderivative_a = a.powi(exponent) / divisor;
        let result = antiderivative_b - antiderivative_a;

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
    fn test_new_rejects_grade_minus_one() {
        let result = PolinomialFunction::new(-1);
        assert!(result.is_err());
    }

    #[test]
    fn test_get_value_grade_0() {
        let poly = PolinomialFunction::new(0).unwrap();
        assert_eq!(poly.get_value(5.0).unwrap(), 1.0); // x^0 = 1
    }

    #[test]
    fn test_get_value_grade_1() {
        let poly = PolinomialFunction::new(1).unwrap();
        assert_eq!(poly.get_value(2.0).unwrap(), 2.0);
        assert_eq!(poly.get_value(-3.0).unwrap(), -3.0);
    }

    #[test]
    fn test_get_value_grade_2() {
        let poly = PolinomialFunction::new(2).unwrap();
        assert_eq!(poly.get_value(3.0).unwrap(), 9.0);
        assert_eq!(poly.get_value(-2.0).unwrap(), 4.0);
    }

    #[test]
    fn test_get_value_negative_grade() {
        let poly = PolinomialFunction::new(-2).unwrap();
        assert_eq!(poly.get_value(2.0).unwrap(), 0.25); // 2^(-2) = 1/4
    }

    #[test]
    fn test_get_value_negative_grade_at_zero() {
        let poly = PolinomialFunction::new(-2).unwrap();
        assert!(poly.get_value(0.0).is_err());
    }

    #[test]
    fn test_get_value_nan_input() {
        let poly = PolinomialFunction::new(2).unwrap();
        assert!(poly.get_value(f32::NAN).is_err());
    }

    #[test]
    fn test_get_value_infinite_input() {
        let poly = PolinomialFunction::new(2).unwrap();
        assert!(poly.get_value(f32::INFINITY).is_err());
    }

    #[test]
    fn test_get_integral_grade_1() {
        let poly = PolinomialFunction::new(1).unwrap();
        // Integrale di x da 0 a x è x^2/2
        assert_eq!(poly.get_integral(2.0).unwrap(), 2.0);
        assert_eq!(poly.get_integral(-2.0).unwrap(), 2.0);
    }

    #[test]
    fn test_get_integral_grade_2() {
        let poly = PolinomialFunction::new(2).unwrap();
        // Integrale di x^2 da 0 a x è x^3/3
        assert_eq!(poly.get_integral(3.0).unwrap(), 9.0);
        assert_eq!(poly.get_integral(-3.0).unwrap(), -9.0);
    }

    #[test]
    fn test_get_integral_grade_minus_one() {
        let poly = PolinomialFunction::new(-1);
        assert!(poly.is_err());
    }

    #[test]
    fn test_get_integral_negative_grade() {
        let poly = PolinomialFunction::new(-2).unwrap();
        // For negative grades from 0, integral is improper
        assert!(poly.get_integral(2.0).is_err());
    }

    #[test]
    fn test_get_integral_nan_input() {
        let poly = PolinomialFunction::new(2).unwrap();
        assert!(poly.get_integral(f32::NAN).is_err());
    }

    #[test]
    fn test_get_integral_infinite_input() {
        let poly = PolinomialFunction::new(2).unwrap();
        assert!(poly.get_integral(f32::INFINITY).is_err());
    }

    // Tests for get_integral_between

    #[test]
    fn test_get_integral_between_grade_1() {
        let poly = PolinomialFunction::new(1).unwrap();
        // ∫₁³ x dx = [x²/2]₁³ = 9/2 - 1/2 = 4
        assert_eq!(poly.get_integral_between(1.0, 3.0).unwrap(), 4.0);
    }

    #[test]
    fn test_get_integral_between_grade_2() {
        let poly = PolinomialFunction::new(2).unwrap();
        // ∫₁³ x² dx = [x³/3]₁³ = 27/3 - 1/3 = 26/3
        let result = poly.get_integral_between(1.0, 3.0).unwrap();
        assert!((result - 26.0/3.0).abs() < 1e-6);
    }

    #[test]
    fn test_get_integral_between_negative_bounds() {
        let poly = PolinomialFunction::new(2).unwrap();
        // ∫₋₂¹ x² dx = [x³/3]₋₂¹ = 1/3 - (-8/3) = 9/3 = 3
        let result = poly.get_integral_between(-2.0, 1.0).unwrap();
        assert!((result - 3.0).abs() < 1e-6);
    }

    #[test]
    fn test_get_integral_between_reversed_bounds() {
        let poly = PolinomialFunction::new(2).unwrap();
        // ∫₃¹ x² dx = -∫₁³ x² dx
        let forward = poly.get_integral_between(1.0, 3.0).unwrap();
        let backward = poly.get_integral_between(3.0, 1.0).unwrap();
        assert!((forward + backward).abs() < 1e-6);
    }

    #[test]
    fn test_get_integral_between_grade_0() {
        let poly = PolinomialFunction::new(0).unwrap();
        // ∫₁⁴ 1 dx = [x]₁⁴ = 4 - 1 = 3
        assert_eq!(poly.get_integral_between(1.0, 4.0).unwrap(), 3.0);
    }

    #[test]
    fn test_get_integral_between_grade_minus_one_same_sign() {
        let poly = PolinomialFunction::new(-1).unwrap();
        // ∫₁³ x⁻¹ dx = [ln(x)]₁³ = ln(3) - ln(1) = ln(3)
        let result = poly.get_integral_between(1.0, 3.0).unwrap();
        assert!((result - 3.0_f32.ln()).abs() < 1e-6);
    }

    #[test]
    fn test_get_integral_between_grade_minus_one_negative_bounds() {
        let poly = PolinomialFunction::new(-1).unwrap();
        // ∫₋₃₋₁ x⁻¹ dx = [ln|x|]₋₃₋₁ = ln(1) - ln(3) = -ln(3)
        let result = poly.get_integral_between(-3.0, -1.0).unwrap();
        assert!((result + 3.0_f32.ln()).abs() < 1e-6);
    }

    #[test]
    fn test_get_integral_between_grade_minus_one_across_zero() {
        let poly = PolinomialFunction::new(-1).unwrap();
        // Integral across 0 is improper and diverges
        assert!(poly.get_integral_between(-1.0, 1.0).is_err());
    }

    #[test]
    fn test_get_integral_between_grade_minus_one_at_zero() {
        let poly = PolinomialFunction::new(-1).unwrap();
        assert!(poly.get_integral_between(0.0, 1.0).is_err());
        assert!(poly.get_integral_between(1.0, 0.0).is_err());
    }

    #[test]
    fn test_get_integral_between_negative_grade_same_sign() {
        let poly = PolinomialFunction::new(-2).unwrap();
        // ∫₁² x⁻² dx = [x⁻¹/(-1)]₁² = -1/2 - (-1/1) = -0.5 + 1 = 0.5
        let result = poly.get_integral_between(1.0, 2.0).unwrap();
        assert!((result - 0.5).abs() < 1e-6);
    }

    #[test]
    fn test_get_integral_between_negative_grade_across_zero() {
        let poly = PolinomialFunction::new(-2).unwrap();
        // Integral across 0 is improper and diverges
        assert!(poly.get_integral_between(-1.0, 1.0).is_err());
    }

    #[test]
    fn test_get_integral_between_negative_grade_at_zero() {
        let poly = PolinomialFunction::new(-2).unwrap();
        assert!(poly.get_integral_between(0.0, 2.0).is_err());
        assert!(poly.get_integral_between(-2.0, 0.0).is_err());
    }

    #[test]
    fn test_get_integral_between_nan_input() {
        let poly = PolinomialFunction::new(2).unwrap();
        assert!(poly.get_integral_between(f32::NAN, 1.0).is_err());
        assert!(poly.get_integral_between(1.0, f32::NAN).is_err());
    }

    #[test]
    fn test_get_integral_between_infinite_input() {
        let poly = PolinomialFunction::new(2).unwrap();
        assert!(poly.get_integral_between(f32::INFINITY, 1.0).is_err());
        assert!(poly.get_integral_between(1.0, f32::INFINITY).is_err());
    }

    #[test]
    fn test_get_integral_between_same_bounds() {
        let poly = PolinomialFunction::new(2).unwrap();
        // ∫₂² x² dx = 0
        assert_eq!(poly.get_integral_between(2.0, 2.0).unwrap(), 0.0);
    }
}

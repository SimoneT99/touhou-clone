//! Clamped function implementation.
//!
//! A clamped function restricts the domain of an inner parameter function to a specified interval,
//! returning the value at the nearest bound for inputs outside the interval.
//!
//! # Mathematical Properties
//!
//! - **Function**: f_clamped(x) = f(clamp(x, a, b)) where a ≤ b
//! - **Integral**: ∫₀ˣ f_clamped(t) dt is computed piecewise across three regions
//! - **Domain**: All real numbers (-∞, +∞)
//! - **Range**: Range of the inner function over [left_bound, right_bound]
//!
//! # Characteristics
//!
//! - For x < left_bound: f_clamped(x) = f(left_bound) (constant)
//! - For left_bound ≤ x ≤ right_bound: f_clamped(x) = f(x) (original function)
//! - For x > right_bound: f_clamped(x) = f(right_bound) (constant)
//!
//! # Integral Computation
//!
//! The integral is computed as the sum of three regions:
//! 1. Left constant region: f(left_bound) × width
//! 2. Middle region: ∫ f(t) dt over the clamped interval
//! 3. Right constant region: f(right_bound) × width

use num::Float;
use serde::{Serialize, Deserialize};
/* use bevy::reflect::Reflect; */

use crate::ParameterFunctions::{ParameterFunction, ParameterFunctionCalculation, error_handling::{ParameterFunctionValueError, ParameterFunctionIntegralError}};

/// A clamped function that restricts an inner function to a bounded interval.
///
/// This function wraps another `ParameterFunction` and clamps its input to
/// the interval [left_bound, right_bound]. Outside this interval, the function
/// returns constant values corresponding to the function evaluated at the bounds.
///
/// # Examples
///
/// ```ignore
/// let inner = ParameterFunction::Linear(LinearFunction::new(1.0, 0.0));
/// let clamped = ClampedFunctionData::new(inner, -1.0, 1.0);
///
/// // Inside bounds: passes through
/// assert_eq!(clamped.get_value(0.5).unwrap(), 0.5);
///
/// // Outside left bound: returns f(-1.0)
/// assert_eq!(clamped.get_value(-5.0).unwrap(), -1.0);
///
/// // Outside right bound: returns f(1.0)
/// assert_eq!(clamped.get_value(5.0).unwrap(), 1.0);
/// ```
///
/// # Use Cases
///
/// - Limiting the range of motion for game objects
/// - Creating plateau effects in parameter curves
/// - Preventing extreme values in physical simulations
#[derive(/* Reflect, */ Serialize, Deserialize, Clone)]
pub struct ClampedFunctionData<T: Float> {
    /// The inner parameter function to be clamped
    /* #[reflect(ignore)] */
    function : Box<ParameterFunction<T>>,

    /// The lower bound of the clamping interval
    left_bound : T,

    /// The upper bound of the clamping interval
    right_bound : T,
    #[cfg(not(feature = "optimized_for_memory"))]
    _clamped_zero_integral_cache : Option<T>,

    #[cfg(not(feature = "optimized_for_memory"))]
    _left_value_cache : Option<T>,

    #[cfg(not(feature = "optimized_for_memory"))]
    _right_value_cache : Option<T>,
}


impl<T: Float> ClampedFunctionData<T> {
    /// Creates a new clamped function with the specified bounds.
    ///
    /// # Arguments
    ///
    /// * `function` - The inner parameter function to clamp
    /// * `left_bound` - The lower bound of the clamping interval
    /// * `right_bound` - The upper bound of the clamping interval
    ///
    /// # Returns
    ///
    /// A new `ClampedFunctionData`, or an error if the bounds are invalid.
    ///
    /// # Errors
    ///
    /// Returns `ParameterFunctionValueError::DomainViolation` if:
    /// - `left_bound` is greater than `right_bound`
    /// - `left_bound` or `right_bound` is NaN
    /// - `left_bound` or `right_bound` is infinite
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let f = ParameterFunction::Linear(LinearFunction::new(2.0, 1.0));
    /// let clamped = ClampedFunctionData::new(f, -10.0, 10.0).unwrap();
    /// assert!(ClampedFunctionData::new(f, 10.0, -10.0).is_err());
    /// ```
    pub fn new(function: ParameterFunction<T>, left_bound: T, right_bound: T) -> Result<Self, ParameterFunctionValueError> {
        if left_bound.is_nan() {
            return Err(ParameterFunctionValueError::DomainViolation(
                "Left bound cannot be NaN".to_string()
            ));
        }
        if right_bound.is_nan() {
            return Err(ParameterFunctionValueError::DomainViolation(
                "Right bound cannot be NaN".to_string()
            ));
        }
        if left_bound.is_infinite() {
            return Err(ParameterFunctionValueError::DomainViolation(
                "Left bound cannot be infinite".to_string()
            ));
        }
        if right_bound.is_infinite() {
            return Err(ParameterFunctionValueError::DomainViolation(
                "Right bound cannot be infinite".to_string()
            ));
        }
        if left_bound > right_bound {
            return Err(ParameterFunctionValueError::DomainViolation(
                format!("Left bound must be less than or equal to right bound, got left={}, right={}", left_bound.to_f64().unwrap_or(f64::NAN), right_bound.to_f64().unwrap_or(f64::NAN))
            ));
        }

        #[cfg(not(feature = "optimized_for_memory"))]
        let _clamped_zero_integral_cache = function.get_integral(
            T::clamp(T::zero(), left_bound, right_bound)
        ).ok();

        #[cfg(not(feature = "optimized_for_memory"))]
        let _left_value_cache = function.get_value(left_bound).ok();

        #[cfg(not(feature = "optimized_for_memory"))]
        let _right_value_cache = function.get_value(right_bound).ok();

        Ok(Self {
            function: Box::new(function),
            left_bound,
            right_bound,
            #[cfg(not(feature = "optimized_for_memory"))]
            _clamped_zero_integral_cache,
            #[cfg(not(feature = "optimized_for_memory"))]
            _left_value_cache,
            #[cfg(not(feature = "optimized_for_memory"))]
            _right_value_cache,
        })
    }


    #[inline]
    fn get_left_value(&self) -> Result<T, ParameterFunctionValueError> {
        #[cfg(not(feature = "optimized_for_memory"))]
        let left_value = match self._left_value_cache {
            Some(val) => val,
            None => self.function.get_value(self.left_bound)?,
        };
        #[cfg(feature = "optimized_for_memory")]
        let left_value = self.function.get_value(self.left_bound)?;
        Ok(left_value)
    }

    #[inline]
    fn get_right_value(&self) -> Result<T, ParameterFunctionValueError> {
         #[cfg(not(feature = "optimized_for_memory"))]
        let right_value = match self._right_value_cache {
            Some(val) => val,
            None => self.function.get_value(self.right_bound)?,
        };
        #[cfg(feature = "optimized_for_memory")]
        let right_value = self.function.get_value(self.right_bound)?;
        Ok(right_value)
    }

    #[inline]
    fn get_clamped_zero_integral(&self) -> Result<T, ParameterFunctionIntegralError> {
        #[cfg(not(feature = "optimized_for_memory"))]
        let clamped_zero_integral = match self._clamped_zero_integral_cache {
            Some(val) => val,
            None => self.function.get_integral(
                T::clamp(T::zero(), self.left_bound, self.right_bound)
            )?,
        };
        #[cfg(feature = "optimized_for_memory")]
        let clamped_zero_integral = self.function.get_integral(
            f32::clamp(0.0, self.left_bound, self.right_bound)
        )?;
        Ok(clamped_zero_integral)
    }

}
impl<T: Float> Default for ClampedFunctionData<T> {

    fn default() -> Self {

        let function = Box::new(ParameterFunction::default());
        let left_bound = T::zero();
        let right_bound = T::one();


        #[cfg(not(feature = "optimized_for_memory"))]
        let _clamped_zero_integral_cache = function.get_integral(
            T::clamp(T::zero(), left_bound, right_bound)
        ).ok();

        #[cfg(not(feature = "optimized_for_memory"))]
        let _left_value_cache = function.get_value(left_bound).ok();

        #[cfg(not(feature = "optimized_for_memory"))]
        let _right_value_cache = function.get_value(right_bound).ok();

        Self {
            function,
            left_bound,
            right_bound,
            #[cfg(not(feature = "optimized_for_memory"))]
            _clamped_zero_integral_cache,
            #[cfg(not(feature = "optimized_for_memory"))]
            _left_value_cache,
            #[cfg(not(feature = "optimized_for_memory"))]
            _right_value_cache,
        }
    }
}

impl<T: Float> ParameterFunctionCalculation<T> for ClampedFunctionData<T> {
    /// Evaluates the clamped function at the given point.
    ///
    /// Computes f_clamped(x) = f(clamp(x, left_bound, right_bound))
    ///
    /// # Arguments
    ///
    /// * `x` - The input value.
    ///
    /// # Returns
    ///
    /// The value of the inner function at the clamped input, or an error if evaluation fails.
    ///
    /// # Errors
    ///
    /// Returns `ParameterFunctionValueError` if the inner function evaluation fails.
    ///
    /// # Behavior
    ///
    /// - If x < left_bound: returns f(left_bound)
    /// - If left_bound ≤ x ≤ right_bound: returns f(x)
    /// - If x > right_bound: returns f(right_bound)
    fn get_value(&self, x: T) -> Result<T, ParameterFunctionValueError> {
        let clamped_input = T::clamp(x, self.left_bound, self.right_bound);
        self.function.get_value(clamped_input)
    }

    /// Computes the definite integral from 0 to `x`.
    ///
    /// For a clamped function, the integral is computed piecewise across three regions:
    ///
    /// 1. **Left constant region** (if 0 or x < left_bound):
    ///    ∫ f(left_bound) dt over the appropriate interval
    ///
    /// 2. **Middle region** (intersection with [left_bound, right_bound]):
    ///    ∫ f(t) dt using the inner function's integral
    ///
    /// 3. **Right constant region** (if 0 or x > right_bound):
    ///    ∫ f(right_bound) dt over the appropriate interval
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
    /// Returns `ParameterFunctionIntegralError` if the inner function integral computation fails.
    ///
    /// # Mathematical Formula
    ///
    /// The result is the sum of three components:
    /// - Left: f(a) × (min(x, a) - min(0, a))
    /// - Middle: F(clamp(x, a, b)) - F(clamp(0, a, b))
    /// - Right: f(b) × (max(x, b) - max(0, b))
    ///
    /// where a = left_bound, b = right_bound, and F is the antiderivative of f.
    fn get_integral(&self, x: T) -> Result<T, ParameterFunctionIntegralError> {

        let clamped_x = T::clamp(x, self.left_bound, self.right_bound);

        let left_value = self.get_left_value()?;
        let right_value = self.get_right_value()?;
        let clamped_zero_integral = self.get_clamped_zero_integral()?;

        let left_integral = left_value * (T::min(x, self.left_bound) - T::min(T::zero(), self.left_bound));
        let right_integral = right_value * (T::max(x, self.right_bound) - T::max(T::zero(), self.right_bound));

        let middle_integral = self.function.get_integral(clamped_x)? - clamped_zero_integral;

        Ok(left_integral + middle_integral + right_integral)
    }

    fn get_integral_between(&self, x_start: T, x_end: T) -> Result<T, ParameterFunctionIntegralError> {

        //general
        let clamped_x_from = T::clamp(x_start, self.left_bound, self.right_bound);
        let clamped_x_to = T::clamp(x_end, self.left_bound, self.right_bound);

        let clamped_zero = T::clamp(T::zero(), self.left_bound, self.right_bound);

        let left_value = self.get_left_value()?;
        let right_value = self.get_right_value()?;

        let from_integral = self.function.get_integral(clamped_x_from)?;
        let to_integral = self.function.get_integral(clamped_x_to)?;
        let integral_of_zero = self.get_clamped_zero_integral()?;

        let min_x_from = T::min(x_start, self.left_bound);
        let min_x_to = T::min(x_end, self.left_bound);

        let max_x_from = T::max(x_start, self.right_bound);
        let max_x_to = T::max(x_end, self.right_bound);
        let left_clamp = T::min(T::zero(), self.left_bound);
        let right_clamp = T::max(T::zero(), self.right_bound);

        //from
        let left_integral_from = left_value * (min_x_from - left_clamp);
        let right_integral_from = right_value * (max_x_from - right_clamp);

        let left_integral_to = left_value * (min_x_to - left_clamp);
        let right_integral_to = right_value * (max_x_to - right_clamp);

        let middle_integral_from = from_integral - integral_of_zero;
        let middle_integral_to = to_integral - integral_of_zero;

        let result = left_integral_to + middle_integral_to + right_integral_to
                          -left_integral_from - middle_integral_from - right_integral_from;

        Ok(result)
    }
}

#[cfg(test)]
mod tests {

    use super::*;
    use crate::ParameterFunctions::BaseFunctions::{BaseFunction, PolinomialFunction};

    fn create_base_function() -> ParameterFunction<f32> {
        // f(x) = x
        ParameterFunction::BASE_FUNCTION(
            BaseFunction::Polinomial(
                PolinomialFunction::new(1).unwrap() //should not cause errors
            )
        )
    }

    fn create_test_function() -> ClampedFunctionData<f32> {
        // f(x) = x, clamped to [-1, 1]
        ClampedFunctionData::new(
            create_base_function(),
            -1.0,
            1.0,
        ).unwrap()
    }

    #[test]
    fn test_get_value_inside_bounds() {
        let f = create_test_function();
        // f(0.5) = 0.5
        assert!((f.get_value(0.5).unwrap() - 0.5).abs() < 1e-6);
    }

    #[test]
    fn test_get_value_at_left_bound() {
        let f = create_test_function();
        // f(-1.0) = -1.0
        assert!((f.get_value(-1.0).unwrap() - (-1.0)).abs() < 1e-6);
    }

    #[test]
    fn test_get_value_at_right_bound() {
        let f = create_test_function();
        // f(1.0) = 1
        assert!((f.get_value(1.0).unwrap() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_get_value_outside_left_bound() {
        let f = create_test_function();
        // Should return f(-2.0) = -1.0
        assert!((f.get_value(-2.0).unwrap() - (-1.0)).abs() < 1e-6);
    }

    #[test]
    fn test_get_value_outside_right_bound() {
        let f = create_test_function();
        // Should return f(3.0) = 1.0
        assert!((f.get_value(3.0).unwrap() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_get_integral_at_zero() {
        let f = create_test_function();
        let val = f.get_integral(0.0).unwrap();
        // At x=0, integral should be 0
        assert!(val.abs() < 1e-6);
    }

    #[test]
    fn test_get_integral_inside_bounds() {
        let f = create_test_function();
        // Integral from 0 to 0.5 of (x) = [x²/2] from 0 to 0.5 = 0.125
        let val = f.get_integral(0.5).unwrap();
        assert!((val - 0.125).abs() < 1e-5);
    }

    #[test]
    fn test_get_integral_outside_right_bound() {
        let f = create_test_function();
        // Should include: integral from 0 to 1 + constant area beyond 1
        let val = f.get_integral(2.0).unwrap();
        // Integral from 0 to 1: [x²/2] = 0.5
        // Plus: f(1.0) * (2 - 1) = 1 * 1 = 1
        // Total: 0.5 + 1 = 1.5
        assert!((val - 1.5).abs() < 1e-5);
    }

    #[test]
    fn test_get_integral_outside_left_bound() {
        let f = create_test_function();
        // Should include constant area from -2 to -1, then integral from -1 to 0
        let val = f.get_integral(-2.0).unwrap();
        // f(x) = x
        // Integral from -1 to 0: [1/2 * x²] from -1 to 0 = 0 - (1/2) = -0.5
        // Integral from -2 to -1: -1 * (-1 - (-2)) = -1 * 1 = -1
        // Total: -0.5 + (-1) = -1.5
        assert!((val - (1.5)).abs() < 1e-5);
    }

    #[test]
    fn test_invalid_bounds() {
        let result = ClampedFunctionData::new(
            create_base_function(),
            1.0,
            -1.0,
        );
        assert!(result.is_err());
    }

    #[test]
    fn test_nan_left_bound() {
        let result = ClampedFunctionData::new(
            create_base_function(),
            f32::NAN,
            1.0,
        );
        assert!(result.is_err());
    }

    #[test]
    fn test_nan_right_bound() {
        let result = ClampedFunctionData::new(
            create_base_function(),
            -1.0,
            f32::NAN,
        );
        assert!(result.is_err());
    }

    #[test]
    fn test_infinite_left_bound() {
        let result = ClampedFunctionData::new(
            create_base_function(),
            f32::NEG_INFINITY,
            1.0,
        );
        assert!(result.is_err());
    }

    #[test]
    fn test_infinite_right_bound() {
        let result = ClampedFunctionData::new(
            create_base_function(),
            -1.0,
            f32::INFINITY,
        );
        assert!(result.is_err());
    }

    #[test]
    fn test_equal_bounds() {
        let result = ClampedFunctionData::new(
            create_base_function(),
            1.0,
            1.0,
        );
        // Equal bounds should be valid
        assert!(result.is_ok());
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
    use crate::ParameterFunctions::BaseFunctions::PolinomialFunction;
    use crate::ParameterFunctions::BaseFunctions::BaseFunction;

    #[cfg(feature = "f64")]
    fn get_baseline_function() -> BaseFunction<f64> {
        BaseFunction::Polinomial(PolinomialFunction::new(2).unwrap())
    }

    #[cfg(not(feature = "f64"))]
    fn get_baseline_function() -> BaseFunction<f32> {
        BaseFunction::Polinomial(PolinomialFunction::new(2).unwrap())
    }

    #[cfg(feature = "f64")]
    fn get_clamped_function() -> ClampedFunctionData<f64> {
        ClampedFunctionData::new(
            ParameterFunction::BASE_FUNCTION(get_baseline_function()),
            -50.0,
            100.0,
        ).unwrap()
    }

    #[cfg(not(feature = "f64"))]
    fn get_clamped_function() -> ClampedFunctionData<f32> {
        ClampedFunctionData::new(
            ParameterFunction::BASE_FUNCTION(get_baseline_function()),
            -50.0,
            100.0,
        ).unwrap()
    }

    //baseline function benchmarks
    #[divan::bench]
    fn baseline_value(bencher: Bencher) {
        let function = get_baseline_function();
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                rng.random_range(-1_000.0..=1_000.0)
            })
            .bench_values(|x| function.get_value(x).unwrap());
    }

    #[divan::bench]
    fn baseline_integral(bencher: Bencher) {
        let function = get_baseline_function();
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                rng.random_range(-1_000.0..=1_000.0)
            })
            .bench_values(|x| function.get_integral(x).unwrap());
    }

    #[divan::bench]
    fn baseline_integral_between(bencher: Bencher) {
        let function = get_baseline_function();
        bencher
            .with_inputs(|| {
                let mut rng_1 = rand::rng();
                let mut rng_2 = rand::rng();
                (
                    rng_1.random_range(-1_000.0..=1_000.0),
                    rng_2.random_range(-1_000.0..=1_000.0),
                )
            })
            .bench_values(|x| function.get_integral_between(x.0, x.1).unwrap());
    }

    //clamped function benchmarks
    #[divan::bench]
    fn clamped_function_value(bencher: Bencher) {
        let function = get_clamped_function();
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
    fn clamped_function_integral(bencher: Bencher) {
        let function = get_clamped_function();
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
    fn clamped_function_integral_between(bencher: Bencher) {
        let function = get_clamped_function();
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

//! Parametric function implementation.
//!
//! A parametric function applies transformations to a base function through
//! scaling and shifting operations in both horizontal and vertical directions:
//! f(x) = A · g(B·(x - C)) + D
//!
//! # Mathematical Properties
//!
//! - **Function**: f(x) = A · g(B·(x - C)) + D
//! - **Integral**: ∫ f(x) dx = (A/B) · ∫ g(B·(x - C)) d(B·(x - C)) + D·x + K
//! - **Domain**: Depends on the base function and horizontal transformations
//! - **Range**: Depends on the base function and vertical transformations
//!
//! # Parameters
//!
//! - **A** (vertical_scale): Vertical scaling factor
//! - **B** (horizontal_scale): Horizontal scaling factor
//! - **C** (horizontal_shift): Horizontal shift
//! - **D** (vertical_shift): Vertical shift

use num::Float;
use serde::{Deserialize, Serialize};
/* use bevy::reflect::Reflect; */
use crate::ParameterFunctions::{
    BaseFunction, ParameterFunctionCalculation,
    error_handling::{ParameterFunctionIntegralError, ParameterFunctionValueError},
};

/// Structure holding transformation parameters for base functions.
///
/// These parameters define how a base function is transformed through
/// scaling and shifting operations.
///
/// # Mathematical Transformation
///
/// Given a base function g(x), the parameters transform it as:
/// f(x) = vertical_scale · g(horizontal_scale · (x - horizontal_shift)) + vertical_shift
///
/// # Examples
///
/// ```ignore
/// let params = BaseFunctionParameters::new(2.0, 1.0, 0.0, 3.0);
/// // This doubles the amplitude and shifts up by 3
/// ```
#[derive(/* Reflect, */ Serialize, Deserialize, Clone)]
pub(super) struct BaseFunctionParameters<T: Float> {
    /// Vertical scaling factor (amplitude multiplier).
    vertical_scale: T,

    /// Horizontal scaling factor (frequency multiplier).
    horizontal_scale: T,

    /// Horizontal shift (phase shift).
    horizontal_shift: T,

    /// Vertical shift (offset).
    vertical_shift: T,
}

impl<T: Float> BaseFunctionParameters<T> {
    /// Creates new base function parameters with specified transformations.
    ///
    /// # Arguments
    ///
    /// * `vertical_scale` - Amplitude scaling factor
    /// * `horizontal_scale` - Frequency scaling factor
    /// * `horizontal_shift` - Phase shift amount
    /// * `vertical_shift` - Vertical offset
    ///
    /// # Examples
    ///
    /// ```ignore
    /// // Double amplitude, half frequency, shift right by 1, shift up by 2
    /// let params = BaseFunctionParameters::new(2.0, 0.5, 1.0, 2.0);
    /// ```
    pub fn new(
        vertical_scale: T,
        horizontal_scale: T,
        horizontal_shift: T,
        vertical_shift: T,
    ) -> Self {
        Self {
            vertical_scale,
            horizontal_scale,
            horizontal_shift,
            vertical_shift,
        }
    }

    //getter and setters

    pub fn get_vertical_scale(&self) -> T {
        self.vertical_scale
    }

    pub fn get_horizontal_scale(&self) -> T {
        self.horizontal_scale
    }

    pub fn get_horizontal_shift(&self) -> T {
        self.horizontal_shift
    }

    pub fn get_vertical_shift(&self) -> T {
        self.vertical_shift
    }

    pub fn set_vertical_scale(&mut self, scale: T) {
        self.vertical_scale = scale;
    }

    pub fn set_horizontal_scale(&mut self, scale: T) {
        self.horizontal_scale = scale;
    }

    pub fn set_horizontal_shift(&mut self, shift: T) {
        self.horizontal_shift = shift;
    }

    pub fn set_vertical_shift(&mut self, shift: T) {
        self.vertical_shift = shift;
    }
}

impl<T: Float> Default for BaseFunctionParameters<T> {
    fn default() -> Self {
        Self {
            vertical_scale: T::one(),
            horizontal_scale: T::one(),
            horizontal_shift: T::zero(),
            vertical_shift: T::zero(),
        }
    }
}

/// A parametric function that applies transformations to a base function.
///
/// This structure wraps a base function and applies scaling and shifting
/// transformations in both horizontal and vertical directions.
///
/// # Mathematical Representation
///
/// f(x) = A · g(B·(x - C)) + D
///
/// Where:
/// - g(x) is the base function
/// - A is the vertical scale
/// - B is the horizontal scale
/// - C is the horizontal shift
/// - D is the vertical shift
///
/// # Examples
///
/// ```ignore
/// use BaseFunction;
/// use ParametricFunction;
///
/// let base = BaseFunction::default();
/// let params = BaseFunctionParameters::new(2.0, 1.0, 0.0, 5.0);
/// let func = ParametricFunction::new(base, params);
/// ```
#[derive(/* Reflect, */ Serialize, Deserialize, Clone)]
pub struct ParametricFunction<T: Float> {
    /// The underlying base function to transform.
    base_function: BaseFunction<T>,

    /// Transformation parameters to apply.
    parameters: BaseFunctionParameters<T>,
}

impl<T: Float> ParametricFunction<T> {
    /// Creates a new parametric function with specified base function and parameters.
    ///
    /// # Arguments
    ///
    /// * `base_function` - The base mathematical function to transform
    /// * `parameters` - Transformation parameters to apply
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let params = BaseFunctionParameters::default();
    /// let func = ParametricFunction::new(BaseFunction::default(), params);
    /// ```
    pub fn new(base_function: BaseFunction<T>, parameters: BaseFunctionParameters<T>) -> Self {
        Self {
            base_function,
            parameters,
        }
    }

    /// Applies horizontal transformations to the input value.
    ///
    /// Computes: B·(x - C) where B is horizontal scale and C is horizontal shift.
    fn modify_x(&self, x: T) -> T {
        self.parameters.get_horizontal_scale() * (x - self.parameters.get_horizontal_shift())
    }
}

impl<T: Float> Default for ParametricFunction<T> {
    fn default() -> Self {
        Self {
            base_function: BaseFunction::default(),
            parameters: BaseFunctionParameters::default(),
        }
    }
}

impl<T: Float> ParameterFunctionCalculation<T> for ParametricFunction<T> {
    /// Evaluates the parametric function at the given point.
    ///
    /// Computes: A · g(B·(x - C)) + D
    ///
    /// # Arguments
    ///
    /// * `x` - The input value.
    ///
    /// # Returns
    ///
    /// The transformed function value, or an error if computation fails.
    ///
    /// # Errors
    ///
    /// Returns `ParameterFunctionValueError` if:
    /// - The input `x` is NaN or infinite
    /// - The transformed input violates the base function's domain
    /// - The result is NaN or infinite
    fn get_value(&self, x: T) -> Result<T, ParameterFunctionValueError> {
        if x.is_nan() {
            return Err(ParameterFunctionValueError::nan());
        }
        if x.is_infinite() {
            return Err(ParameterFunctionValueError::infinite());
        }

        let modified_x = self.modify_x(x);
        let base_value = self.base_function.get_value(modified_x)?;

        let result = self.parameters.get_vertical_scale() * base_value
            + self.parameters.get_vertical_shift();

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
    /// For a parametric function f(x) = A · g(B·(x - C)) + D, the integral is:
    /// ∫₀ˣ f(t) dt = (A/B) · [G(B·(x - C)) - G(-B·C)] + D·x
    ///
    /// Where G is the antiderivative of g.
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
    /// - The horizontal scale is zero (division by zero)
    /// - The base function's integral is undefined
    /// - The result is NaN or infinite
    fn get_integral(&self, x: T) -> Result<T, ParameterFunctionIntegralError> {
        if x.is_nan() {
            return Err(ParameterFunctionValueError::nan().into());
        }
        if x.is_infinite() {
            return Err(ParameterFunctionValueError::infinite().into());
        }

        let horizontal_scale = self.parameters.get_horizontal_scale();
        if horizontal_scale == T::zero() {
            return Err(ParameterFunctionIntegralError::UndefinedIntegral(
                "Horizontal scale cannot be zero".to_string(),
            ));
        }

        let modified_x = self.modify_x(x);
        let base_integral = self.base_function.get_integral(modified_x)?;

        let result = (self.parameters.get_vertical_scale() / horizontal_scale) * base_integral
            + self.parameters.get_vertical_shift() * x;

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
    use crate::ParameterFunctions::BaseFunctions::PolinomialFunction;

    #[test]
    fn test_base_function_parameters_new() {
        let params = BaseFunctionParameters::<f32>::new(2.0, 3.0, 1.0, 0.5);
        assert_eq!(params.get_vertical_scale(), 2.0);
        assert_eq!(params.get_horizontal_scale(), 3.0);
        assert_eq!(params.get_horizontal_shift(), 1.0);
        assert_eq!(params.get_vertical_shift(), 0.5);
    }

    #[test]
    fn test_base_function_parameters_default() {
        let params = BaseFunctionParameters::<f32>::default();
        assert_eq!(params.get_vertical_scale(), 1.0);
        assert_eq!(params.get_horizontal_scale(), 1.0);
        assert_eq!(params.get_horizontal_shift(), 0.0);
        assert_eq!(params.get_vertical_shift(), 0.0);
    }

    #[test]
    fn test_base_function_parameters_setters() {
        let mut params = BaseFunctionParameters::default();
        params.set_vertical_scale(2.5);
        params.set_horizontal_scale(1.5);
        params.set_horizontal_shift(3.0);
        params.set_vertical_shift(4.0);

        assert_eq!(params.get_vertical_scale(), 2.5);
        assert_eq!(params.get_horizontal_scale(), 1.5);
        assert_eq!(params.get_horizontal_shift(), 3.0);
        assert_eq!(params.get_vertical_shift(), 4.0);
    }

    #[test]
    fn test_parametric_function_identity() {
        let params = BaseFunctionParameters::default();
        let injected_function = BaseFunction::default();
        let unmodified_value = injected_function.get_value(5.0).unwrap();
        let unmodified_integral = injected_function.get_integral(5.0).unwrap();
        let func = ParametricFunction::new(BaseFunction::default(), params);

        assert_eq!(func.get_integral(5.0).unwrap(), unmodified_integral);
        assert_eq!(func.get_value(5.0).unwrap(), unmodified_value);
    }

    #[test]
    fn test_parametric_function_calculation() {
        let params = BaseFunctionParameters::new(5.0, 6.0, 7.0, 8.0);
        let injected_function = BaseFunction::Polinomial(PolinomialFunction::new(3).unwrap());

        let func = ParametricFunction::new(injected_function, params);
        let x = 3.0;

        let value = func.get_value(x).unwrap();
        let integral = func.get_integral(x).unwrap();

        assert_eq!(value, -69112.0);
        assert_eq!(integral, 69144.0);
    }

    #[test]
    fn test_parametric_function_nan_input() {
        let func = ParametricFunction::default();
        assert!(func.get_value(f32::NAN).is_err());
        assert!(func.get_integral(f32::NAN).is_err());
    }

    #[test]
    fn test_parametric_function_infinite_input() {
        let func = ParametricFunction::default();
        assert!(func.get_value(f32::INFINITY).is_err());
        assert!(func.get_integral(f32::INFINITY).is_err());
    }

    #[test]
    fn test_parametric_function_zero_horizontal_scale() {
        let params = BaseFunctionParameters::new(1.0, 0.0, 0.0, 0.0);
        let func = ParametricFunction::new(BaseFunction::default(), params);
        assert!(func.get_integral(5.0).is_err());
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

    #[cfg(feature = "f64")]
    fn get_baseline_function() -> BaseFunction<f64> {
        BaseFunction::Polinomial(PolinomialFunction::new(2).unwrap())
    }

    #[cfg(not(feature = "f64"))]
    fn get_baseline_function() -> BaseFunction<f32> {
        BaseFunction::Polinomial(PolinomialFunction::new(2).unwrap())
    }

    #[cfg(feature = "f64")]
    fn get_parametric_function() -> ParametricFunction<f64> {
        let mut rng = rand::thread_rng();
        let a = loop {
            let val = rng.gen_range(-5.0..5.0);
            if val.abs() > f64::EPSILON {
                break val;
            }
        };
        let b = loop {
            let val = rng.gen_range(-5.0..5.0);
            if val.abs() > f64::EPSILON {
                break val;
            }
        };
        let c = rng.gen_range(-100.0..100.0);
        let d = rng.gen_range(-100.0..100.0);
        ParametricFunction::new(
            get_baseline_function(),
            BaseFunctionParameters::new(a, b, c, d),
        )
    }

    #[cfg(not(feature = "f64"))]
    fn get_parametric_function() -> ParametricFunction<f32> {
        let mut rng = rand::thread_rng();
        let a = loop {
            let val = rng.gen_range(-5.0..5.0);
            if val.abs() > f32::EPSILON {
                break val;
            }
        };
        let b = loop {
            let val = rng.gen_range(-5.0..5.0);
            if val.abs() > f32::EPSILON {
                break val;
            }
        };
        let c = rng.gen_range(-100.0..100.0);
        let d = rng.gen_range(-100.0..100.0);
        ParametricFunction::new(
            get_baseline_function(),
            BaseFunctionParameters::new(a, b, c, d),
        )
    }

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

    //parametric function benchmarks
    #[divan::bench]
    fn parametric_function_value(bencher: Bencher) {
        let function = get_parametric_function();
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                rng.random_range(-1_000.0..=1_000.0)
            })
            .bench_values(|x| function.get_value(x).unwrap());
    }

    #[divan::bench]
    fn parametric_function_integral(bencher: Bencher) {
        let function = get_parametric_function();
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                rng.random_range(-1_000.0..=1_000.0)
            })
            .bench_values(|x| function.get_integral(x).unwrap());
    }

    #[divan::bench]
    fn parametric_function_integral_between(bencher: Bencher) {
        let function = get_parametric_function();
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
}

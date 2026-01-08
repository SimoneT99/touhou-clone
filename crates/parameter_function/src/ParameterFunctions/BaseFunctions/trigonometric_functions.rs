//! Trigonometric function implementation.
//!
//! This module provides basic trigonometric and inverse trigonometric functions
//! for use as parameter functions: sine, cosine, tangent, arcsine, arccosine, arctangent.
//!
//! # Mathematical Properties
//!
//! - **Sine**:      f(x) = sin(x),      ∫ sin(x) dx = -cos(x) + C
//! - **Cosine**:    f(x) = cos(x),      ∫ cos(x) dx = sin(x) + C
//! - **Tangent**:   f(x) = tan(x),      ∫ tan(x) dx = -ln|cos(x)| + C
//! - **ArcSine**:   f(x) = asin(x),     ∫ asin(x) dx = x·asin(x) + sqrt(1-x²) + C
//! - **ArcCosine**: f(x) = acos(x),     ∫ acos(x) dx = x·acos(x) - sqrt(1-x²) + C
//! - **ArcTangent**:f(x) = atan(x),     ∫ atan(x) dx = x·atan(x) - 0.5·ln(1+x²) + C
//!
//! # Domain and Range
//!
//! - Sine, Cosine, Tangent: Domain (-∞, +∞)
//! - ArcSine, ArcCosine:    Domain [-1, 1]
//! - Tangent: Undefined for odd multiples of π/2
//!
//! # Error Handling
//!
//! Returns errors for domain violations (e.g., asin(x) for |x| > 1).
//! NaN or infinite input values are also rejected.

use num::Float;
use serde::{Serialize, Deserialize};
/* use bevy::reflect::Reflect; */

use crate::ParameterFunctions::{
    ParameterFunctionCalculation,
    error_handling::{ParameterFunctionValueError, ParameterFunctionIntegralError}
};

#[derive(/* Reflect, */ Serialize, Deserialize, Clone)]
pub enum TrigonometricFunctionType {
    Sine,
    Cosine,
    Tangent,
    ArcSine,
    ArcCosine,
    ArcTangent,
}

/// Supported trigonometric and inverse trigonometric functions.
#[derive(/* Reflect, */ Serialize, Deserialize, Clone)]
pub struct TrigonometricFunction<T : Float> {
    _marker : std::marker::PhantomData<T>,
    fn_type : TrigonometricFunctionType,
}

impl<T: Float> TrigonometricFunction<T> {

    /// Creates a new trigonometric function of the specified type.
    ///
    /// # Arguments
    ///
    /// * `fn_type` - The type of trigonometric function to create.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let sine_fn = TrigonometricFunction::new(TrigonometricFunctionType::Sine);
    /// let value = sine_fn.get_value(std::f32::consts::FRAC_PI_2).unwrap(); // Should be 1.0
    /// ```
    pub fn new(fn_type : TrigonometricFunctionType) -> Self {
        Self {
            _marker : std::marker::PhantomData,
            fn_type,
        }
    }

    pub fn get_type(&self) -> &TrigonometricFunctionType {
        &self.fn_type
    }
}

impl<T: Float> Default for TrigonometricFunction<T> {

    /// Creates a default trigonometric function (Sine).
    fn default() -> Self {
        Self::new(TrigonometricFunctionType::Sine)
    }
}

impl<T: Float> ParameterFunctionCalculation<T> for TrigonometricFunction<T> {
    /// Evaluates the trigonometric function at the given point.
    ///
    /// # Arguments
    /// * `x` - The input value.
    ///
    /// # Returns
    /// The function value, or an error if computation fails.
    ///
    /// # Errors
    /// Returns `ParameterFunctionValueError` if:
    /// - The input is NaN or infinite
    /// - The input is outside the domain for ArcSine/ArcCosine
    /// - The result is NaN or infinite
    fn get_value(&self, x: T) -> Result<T, ParameterFunctionValueError> {
        if x.is_nan() {
            return Err(ParameterFunctionValueError::nan());
        }
        if x.is_infinite() {
            return Err(ParameterFunctionValueError::infinite());
        }
        let result = match self.get_type() {
            TrigonometricFunctionType::Sine => x.sin(),
            TrigonometricFunctionType::Cosine => x.cos(),
            TrigonometricFunctionType::Tangent =>  x.tan(), // Note: tangent is undefined for odd multiples of π/2, todo handle this case properly
            TrigonometricFunctionType::ArcSine => {
                if x >= -T::one() && x <= T::one() { x.asin() }
                else { return Err(ParameterFunctionValueError::DomainViolation(
                    format!("asin(x) undefined for |x| > 1, got x = {}", x.to_f64().unwrap_or(f64::NAN))
                )); }
            }
            TrigonometricFunctionType::ArcCosine => {
                if x >= -T::one() && x <= T::one() { x.acos() }
                else { return Err(ParameterFunctionValueError::DomainViolation(
                    format!("acos(x) undefined for |x| > 1, got x = {}", x.to_f64().unwrap_or(f64::NAN))
                )); }
            }
            TrigonometricFunctionType::ArcTangent => x.atan(),
        };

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
    /// # Arguments
    /// * `x` - The upper bound of integration.
    ///
    /// # Returns
    /// The integral value, or an error if computation fails.
    ///
    /// # Errors
    /// Returns `ParameterFunctionIntegralError` if:
    /// - The input is NaN or infinite
    /// - The input is outside the domain for ArcSine/ArcCosine
    /// - The result is NaN or infinite
    fn get_integral(&self, x: T) -> Result<T, ParameterFunctionIntegralError> {
        if x.is_nan() {
            return Err(ParameterFunctionValueError::nan().into());
        }
        if x.is_infinite() {
            return Err(ParameterFunctionValueError::infinite().into());
        }

        let integral_value = match self.get_type() {
            TrigonometricFunctionType::Sine => -x.cos(),
            TrigonometricFunctionType::Cosine => x.sin(),
            TrigonometricFunctionType::Tangent => {
                // Integral of tan(x) is -ln|cos(x)|
                let cos_x = x.cos();
                if cos_x == T::zero() {
                    return Err(ParameterFunctionIntegralError::UndefinedIntegral(
                        "Integral of tan(x) undefined for x = (2k+1)·π/2".to_string()
                    ));
                }
                -cos_x.abs().ln()
            }
            TrigonometricFunctionType::ArcSine => {
                if x >= -T::one() && x <= T::one() {
                    x * x.asin() + (T::one() - x * x).sqrt()
                } else {
                    return Err(ParameterFunctionValueError::DomainViolation(
                        format!("asin(x) undefined for |x| > 1, got x = {}", x.to_f64().unwrap_or(f64::NAN))
                    ).into());
                }
            }
            TrigonometricFunctionType::ArcCosine => {
                if x >= -T::one() && x <= T::one() {
                    -x * x.acos() + (T::one() - x * x).sqrt()
                } else {
                    return Err(ParameterFunctionValueError::DomainViolation(
                        format!("acos(x) undefined for |x| > 1, got x = {}", x.to_f64().unwrap_or(f64::NAN))
                    ).into());
                }
            }
            TrigonometricFunctionType::ArcTangent => {
                x * x.atan() - T::from(0.5).unwrap() * (T::one() + x * x).ln()
            }
        };

        if integral_value.is_nan() {
            return Err(ParameterFunctionValueError::result_nan().into());
        }

        if integral_value.is_infinite() {
            return Err(ParameterFunctionValueError::result_infinite().into());
        }

        return Ok(integral_value);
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
    use crate::ParameterFunctions::BaseFunctions::TrigonometricFunction;

    #[cfg(feature = "f64")]
    fn get_sine_function() -> TrigonometricFunction<f64> {
        TrigonometricFunction::new(TrigonometricFunctionType::Sine)
    }

    #[cfg(not(feature = "f64"))]
    fn get_sine_function() -> TrigonometricFunction<f32> {
        TrigonometricFunction::new(TrigonometricFunctionType::Sine)
    }

    #[cfg(feature = "f64")]
    fn get_cosine_function() -> TrigonometricFunction<f64> {
        TrigonometricFunction::new(TrigonometricFunctionType::Cosine)
    }

    #[cfg(not(feature = "f64"))]
    fn get_cosine_function() -> TrigonometricFunction<f32> {
        TrigonometricFunction::new(TrigonometricFunctionType::Cosine)
    }

    #[cfg(feature = "f64")]
    fn get_tangent_function() -> TrigonometricFunction<f64> {
        TrigonometricFunction::new(TrigonometricFunctionType::Tangent)
    }

    #[cfg(not(feature = "f64"))]
    fn get_tangent_function() -> TrigonometricFunction<f32> {
        TrigonometricFunction::new(TrigonometricFunctionType::Tangent)
    }

    #[cfg(feature = "f64")]
    fn get_arcsine_function() -> TrigonometricFunction<f64> {
        TrigonometricFunction::new(TrigonometricFunctionType::ArcSine)
    }

    #[cfg(not(feature = "f64"))]
    fn get_arcsine_function() -> TrigonometricFunction<f32> {
        TrigonometricFunction::new(TrigonometricFunctionType::ArcSine)
    }

    #[cfg(feature = "f64")]
    fn get_arccosine_function() -> TrigonometricFunction<f64> {
        TrigonometricFunction::new(TrigonometricFunctionType::ArcCosine)
    }

    #[cfg(not(feature = "f64"))]
    fn get_arccosine_function() -> TrigonometricFunction<f32> {
        TrigonometricFunction::new(TrigonometricFunctionType::ArcCosine)
    }

    #[cfg(feature = "f64")]
    fn get_arctangent_function() -> TrigonometricFunction<f64> {
        TrigonometricFunction::new(TrigonometricFunctionType::ArcTangent)
    }

    #[cfg(not(feature = "f64"))]
    fn get_arctangent_function() -> TrigonometricFunction<f32> {
        TrigonometricFunction::new(TrigonometricFunctionType::ArcTangent)
    }

    //Sine

    #[divan::bench]
    fn sine_function_value(bencher: Bencher) {
        let function = get_sine_function();
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                rng.random_range(-1_000.0..=1_000.0)
            })
            .bench_values(|x| function.get_value(x).unwrap());
    }

    #[divan::bench]
    fn sine_function_integral(bencher: Bencher) {
        let function = get_sine_function();
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                rng.random_range(-1_000.0..=1_000.0)
            })
            .bench_values(|x| function.get_integral(x).unwrap());
    }

    #[divan::bench]
    fn sine_function_integral_between(bencher: Bencher) {
        let function = get_sine_function();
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

    //Cosine
    #[divan::bench]
    fn cosine_function_value(bencher: Bencher) {
        let function = get_cosine_function();
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                rng.random_range(-1_000.0..=1_000.0)
            })
            .bench_values(|x| function.get_value(x).unwrap());
    }

    #[divan::bench]
    fn cosine_function_integral(bencher: Bencher) {
        let function = get_cosine_function();
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                rng.random_range(-1_000.0..=1_000.0)
            })
            .bench_values(|x| function.get_integral(x).unwrap());
    }

    #[divan::bench]
    fn cosine_function_integral_between(bencher: Bencher) {
        let function = get_cosine_function();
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

    //Tangent
    #[cfg(feature = "f64")]
    #[divan::bench]
    fn tangent_function_value(bencher: Bencher) {
        let function = get_tangent_function();
        bencher
            .with_inputs(|| {
                let mut rng = rand::thread_rng();
                let x = rng.gen_range(-1_000.0..=1_000.0);
                let pi_half = std::f64::consts::FRAC_PI_2;
                let remainder = (x / pi_half).round() * pi_half;
                if (x - remainder).abs() < 0.01 { x + 0.1 } else { x }
            })
            .bench_values(|x| function.get_value(x).unwrap());
    }

    #[cfg(not(feature = "f64"))]
    #[divan::bench]
    fn tangent_function_value(bencher: Bencher) {
        let function = get_tangent_function();
        bencher
            .with_inputs(|| {
                let mut rng = rand::thread_rng();
                let x = rng.gen_range(-1_000.0..=1_000.0);
                let pi_half = std::f32::consts::FRAC_PI_2;
                let remainder = (x / pi_half).round() * pi_half;
                if (x - remainder).abs() < 0.01 { x + 0.1 } else { x }
            })
            .bench_values(|x| function.get_value(x).unwrap());
    }

    #[cfg(feature = "f64")]
    #[divan::bench]
    fn tangent_function_integral(bencher: Bencher) {
        let function = get_tangent_function();
        bencher
            .with_inputs(|| {
                let mut rng = rand::thread_rng();
                let x = rng.gen_range(-1_000.0..=1_000.0);
                let pi_half = std::f64::consts::FRAC_PI_2;
                let remainder = (x / pi_half).round() * pi_half;
                if (x - remainder).abs() < 0.01 { x + 0.1 } else { x }
            })
            .bench_values(|x| function.get_integral(x).unwrap_or(0.0));
    }

    #[cfg(not(feature = "f64"))]
    #[divan::bench]
    fn tangent_function_integral(bencher: Bencher) {
        let function = get_tangent_function();
        bencher
            .with_inputs(|| {
                let mut rng = rand::thread_rng();
                let x = rng.gen_range(-1_000.0..=1_000.0);
                let pi_half = std::f32::consts::FRAC_PI_2;
                let remainder = (x / pi_half).round() * pi_half;
                if (x - remainder).abs() < 0.01 { x + 0.1 } else { x }
            })
            .bench_values(|x| function.get_integral(x).unwrap_or(0.0));
    }

    #[cfg(feature = "f64")]
    #[divan::bench]
    fn tangent_function_integral_between(bencher: Bencher) {
        let function = get_tangent_function();
        bencher
            .with_inputs(|| {
                let mut rng = rand::thread_rng();
                let x1 = rng.gen_range(-1_000.0..=1_000.0);
                let x2 = rng.gen_range(-1_000.0..=1_000.0);
                let pi_half = std::f64::consts::FRAC_PI_2;

                let adjust = |x: f64| {
                    let remainder = (x / pi_half).round() * pi_half;
                    if (x - remainder).abs() < 0.01 { x + 0.1 } else { x }
                };

                (adjust(x1), adjust(x2))
            })
            .bench_values(|x| function.get_integral_between(x.0, x.1).unwrap_or(0.0));
    }

    #[cfg(not(feature = "f64"))]
    #[divan::bench]
    fn tangent_function_integral_between(bencher: Bencher) {
        let function = get_tangent_function();
        bencher
            .with_inputs(|| {
                let mut rng = rand::thread_rng();
                let x1 = rng.gen_range(-1_000.0..=1_000.0);
                let x2 = rng.gen_range(-1_000.0..=1_000.0);
                let pi_half = std::f32::consts::FRAC_PI_2;

                let adjust = |x: f32| {
                    let remainder = (x / pi_half).round() * pi_half;
                    if (x - remainder).abs() < 0.01 { x + 0.1 } else { x }
                };

                (adjust(x1), adjust(x2))
            })
            .bench_values(|x| function.get_integral_between(x.0, x.1).unwrap_or(0.0));
    }

    //ArcSine
    #[divan::bench]
    fn arcsine_function_value(bencher: Bencher) {
        let function = get_arcsine_function();
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                rng.random_range(-1.0..=1.0)
            })
            .bench_values(|x| function.get_value(x).unwrap());
    }

    #[divan::bench]
    fn arcsine_function_integral(bencher: Bencher) {
        let function = get_arcsine_function();
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                rng.random_range(-1.0..=1.0)
            })
            .bench_values(|x| function.get_integral(x).unwrap());
    }

    #[divan::bench]
    fn arcsine_function_integral_between(bencher: Bencher) {
        let function = get_arcsine_function();
        bencher
            .with_inputs(|| {
                let mut rng_1 = rand::rng();
                let mut rng_2 = rand::rng();
                (
                    rng_1.random_range(-1.0..=1.0),
                    rng_2.random_range(-1.0..=1.0),
                )
            })
            .bench_values(|x| function.get_integral_between(x.0, x.1).unwrap());
    }

    //ArcCosine
    #[divan::bench]
    fn arccosine_function_value(bencher: Bencher) {
        let function = get_arccosine_function();
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                rng.random_range(-1.0..=1.0)
            })
            .bench_values(|x| function.get_value(x).unwrap());
    }

    #[divan::bench]
    fn arccosine_function_integral(bencher: Bencher) {
        let function = get_arccosine_function();
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                rng.random_range(-1.0..=1.0)
            })
            .bench_values(|x| function.get_integral(x).unwrap());
    }

    #[divan::bench]
    fn arccosine_function_integral_between(bencher: Bencher) {
        let function = get_arccosine_function();
        bencher
            .with_inputs(|| {
                let mut rng_1 = rand::rng();
                let mut rng_2 = rand::rng();
                (
                    rng_1.random_range(-1.0..=1.0),
                    rng_2.random_range(-1.0..=1.0),
                )
            })
            .bench_values(|x| function.get_integral_between(x.0, x.1).unwrap());
    }

    //ArcTangent
    #[divan::bench]
    fn arctangent_function_value(bencher: Bencher) {
        let function = get_arctangent_function();
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                rng.random_range(-1_000.0..=1_000.0)
            })
            .bench_values(|x| function.get_value(x).unwrap());
    }

    #[divan::bench]
    fn arctangent_function_integral(bencher: Bencher) {
        let function = get_arctangent_function();
        bencher
            .with_inputs(|| {
                let mut rng = rand::rng();
                rng.random_range(-1_000.0..=1_000.0)
            })
            .bench_values(|x| function.get_integral(x).unwrap());
    }

    #[divan::bench]
    fn arctangent_function_integral_between(bencher: Bencher) {
        let function = get_arctangent_function();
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

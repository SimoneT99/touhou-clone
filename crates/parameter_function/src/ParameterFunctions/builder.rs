//! Builder pattern for constructing parameter functions.
//!
//! This module provides a easier interface for building parameter functions
//!
//! # Builder Pattern
//!
//! The builder allows you to:
//! - Start with a base function
//! - Apply vertical and horizontal transformations
//! - Add domain clamps to restrict the input range
//!
//! # Examples
//!
//! ```ignore
//! let mut builder = StandardParameterFunctionBuilder::new();
//! let function = builder
//!     .with_base_function(BaseFunction::CONSTANT(ConstantFunction::new(5.0)))
//!     .with_vertical_scaling(2.0)
//!     .with_horizontal_shift(1.0)
//!     .with_clamps(0.0, 10.0)
//!     .get_function()
//!     .unwrap();
//! ```

use crate::ParameterFunctions::{
    BaseFunctions::{BaseFunction, BaseFunctionParameters, ParametricFunction},
    CompositeFunctions::ClampedFunctionData,
    ParameterFunction,
};
use num::Float;

/// Standard builder implementation for constructing parameter functions.
///
/// This builder uses an easy interface to construct complex parameter functions
/// from simpler components. It handles the composition of base functions with
/// parametric transformations and optional clamping.
///
/// # Type Parameters
///
/// * `T` - The floating-point type used for calculations (typically `f32` or `f64`)
#[derive(Clone)]
pub struct StandardParameterFunctionBuilder<T: Float> {
    starting_function: Option<BaseFunction<T>>,
    vertical_shift: T,
    horizontal_shift: T,
    horizontal_scaling: T,
    vertical_scaling: T,
    left_clamp: Option<T>,
    right_clamp: Option<T>,
}

impl<T: Float> StandardParameterFunctionBuilder<T> {
    /// Creates a new builder with default values.
    ///
    /// Default values:
    /// - No base function
    /// - Zero vertical and horizontal shifts
    /// - Unit vertical and horizontal scaling
    /// - No clamps
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let builder = StandardParameterFunctionBuilder::<f32>::new();
    /// ```
    pub fn new() -> Self {
        StandardParameterFunctionBuilder {
            starting_function: None,
            vertical_shift: T::zero(),
            horizontal_shift: T::zero(),
            horizontal_scaling: T::one(),
            vertical_scaling: T::one(),
            left_clamp: None,
            right_clamp: None,
        }
    }
}

impl Default for StandardParameterFunctionBuilder<f32> {
    fn default() -> Self { // it's important that the default does not set neither the clamp or the parameters
        Self::new()
    }
}

/// Trait defining the interface for parameter function builders.
///
/// Implementors of this trait provide a fluent interface for constructing
/// parameter functions with various transformations and constraints.
///
/// # Type Parameters
///
/// * `T` - The floating-point type used for calculations
pub trait ParameterFunctionBuilder<T: Float> {
    /// Sets the base function for the parameter function.
    ///
    /// # Arguments
    ///
    /// * `function` - The base function to use as the starting point
    ///
    /// # Returns
    ///
    /// A mutable reference to self for method chaining
    fn with_base_function(&mut self, function: BaseFunction<T>) -> &mut Self;

    /// Sets the vertical shift (y-axis translation).
    ///
    /// This shifts the function output by a constant value: f(x) + shift
    ///
    /// # Arguments
    ///
    /// * `shift` - The amount to shift vertically
    ///
    /// # Returns
    ///
    /// A mutable reference to self for method chaining
    fn with_vertical_shift(&mut self, shift: T) -> &mut Self;

    /// Sets the horizontal shift (x-axis translation).
    ///
    /// This shifts the function input: f(x - shift)
    ///
    /// # Arguments
    ///
    /// * `shift` - The amount to shift horizontally
    ///
    /// # Returns
    ///
    /// A mutable reference to self for method chaining
    fn with_horizontal_shift(&mut self, shift: T) -> &mut Self;

    /// Sets the horizontal scaling (x-axis stretch/compression).
    ///
    /// This scales the input: f(x / scaling)
    ///
    /// # Arguments
    ///
    /// * `scaling` - The horizontal scaling factor
    ///
    /// # Returns
    ///
    /// A mutable reference to self for method chaining
    fn with_horizontal_scaling(&mut self, scaling: T) -> &mut Self;

    /// Sets the vertical scaling (y-axis stretch/compression).
    ///
    /// This scales the output: f(x) * scaling
    ///
    /// # Arguments
    ///
    /// * `scaling` - The vertical scaling factor
    ///
    /// # Returns
    ///
    /// A mutable reference to self for method chaining
    fn with_vertical_scaling(&mut self, scaling: T) -> &mut Self;

    /// Sets domain clamps (input range restrictions).
    ///
    /// The resulting function will be restricted to the domain [left, right].
    /// Both clamps must be provided together.
    ///
    /// # Arguments
    ///
    /// * `left` - The left bound of the domain
    /// * `right` - The right bound of the domain
    ///
    /// # Returns
    ///
    /// A mutable reference to self for method chaining
    fn with_clamps(&mut self, left: T, right: T) -> &mut Self;

    /// Builds and returns the constructed parameter function.
    ///
    /// # Returns
    ///
    /// `Some(ParameterFunction<T>)` if a base function was provided,
    /// `None` otherwise
    ///
    /// # Panics
    ///
    /// Panics if only one clamp is set (both must be provided together)
    fn get_function(&self) -> Option<ParameterFunction<T>>;
}

impl<T: Float> StandardParameterFunctionBuilder<T> {
    /// Checks if a parametric layer is needed.
    ///
    /// A parametric layer wraps the base function with transformations.
    /// It's needed when any scaling or shift is non-default.
    ///
    /// # Returns
    ///
    /// `true` if any transformation is applied, `false` otherwise
    #[inline]
    pub fn need_parametric_layer(&self) -> bool {
        return self.vertical_scaling != T::one()
            || self.horizontal_scaling != T::one()
            || self.horizontal_shift != T::zero()
            || self.vertical_shift != T::zero();
    }

    /// Checks if clamps need to be applied.
    ///
    /// # Returns
    ///
    /// `true` if at least one clamp is set, `false` otherwise
    #[inline]
    pub fn need_clamps(&self) -> bool {
        return self.left_clamp.is_some() || self.right_clamp.is_some();
    }
}

impl<T: Float> ParameterFunctionBuilder<T> for StandardParameterFunctionBuilder<T> {
    fn with_base_function(&mut self, function: BaseFunction<T>) -> &mut Self {
        self.starting_function = Some(function);
        self
    }

    fn with_vertical_shift(&mut self, shift: T) -> &mut Self {
        self.vertical_shift = shift;
        self
    }

    fn with_horizontal_shift(&mut self, shift: T) -> &mut Self {
        self.horizontal_shift = shift;
        self
    }

    fn with_horizontal_scaling(&mut self, scaling: T) -> &mut Self {
        self.horizontal_scaling = scaling;
        self
    }

    fn with_vertical_scaling(&mut self, scaling: T) -> &mut Self {
        self.vertical_scaling = scaling;
        self
    }

    fn with_clamps(&mut self, left: T, right: T) -> &mut Self {
        self.left_clamp = Some(left);
        self.right_clamp = Some(right);
        self
    }

    fn get_function(&self) -> Option<ParameterFunction<T>> {
        // Obtain the base function (fail early if none provided)
        let base = self.starting_function.clone()?;

        // Start from either a plain base function or a parametric wrapper
        let mut function = if self.need_parametric_layer() {
            let parameters = BaseFunctionParameters::new(
                self.vertical_scaling,
                self.horizontal_scaling,
                self.horizontal_shift,
                self.vertical_shift,
            );

            ParameterFunction::PARAMETRIC_FUNCTION(ParametricFunction::new(base, parameters))
        } else {
            ParameterFunction::BASE_FUNCTION(base)
        };

        // Apply clamps only when both bounds are provided
        if self.need_clamps() {
            assert!(
                self.left_clamp.is_some() && self.right_clamp.is_some(),
                "Both left and right clamps must be provided to create a clamped function."
            );
            let clamped = ClampedFunctionData::new(
                function,
                self.left_clamp.unwrap(),
                self.right_clamp.unwrap(),
            )
            .unwrap();
            function = ParameterFunction::CLAMPED_FUNCTION(clamped);
        }

        Some(function)
    }
}


//  _____  _____  ____  _____
// |_   _|| ____|/ ___||_   _|
//   | |  |  _|  \___ \  | |
//   | |  | |___  ___) | | |
//   |_|  |_____||____/  |_|
// ---------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ParameterFunctions::BaseFunctions::ConstantFunction;

    #[test]
    fn test_builder_without_base_function_returns_none() {
        let builder = StandardParameterFunctionBuilder::<f32>::new();
        assert!(builder.get_function().is_none());
    }

    #[test]
    fn test_builder_with_only_base_function() {
        let mut builder = StandardParameterFunctionBuilder::<f32>::new();
        let base = BaseFunction::Constant(ConstantFunction::new(5.0));
        builder.with_base_function(base);

        let function = builder.get_function();
        assert!(function.is_some());
    }

    #[test]
    fn test_need_parametric_layer_with_default_values() {
        let builder = StandardParameterFunctionBuilder::<f32>::new();
        assert!(!builder.need_parametric_layer());
    }

    #[test]
    fn test_need_parametric_layer_with_vertical_scaling() {
        let mut builder = StandardParameterFunctionBuilder::<f32>::new();
        builder.with_vertical_scaling(2.0);
        assert!(builder.need_parametric_layer());
    }

    #[test]
    fn test_need_parametric_layer_with_horizontal_shift() {
        let mut builder = StandardParameterFunctionBuilder::<f32>::new();
        builder.with_horizontal_shift(1.0);
        assert!(builder.need_parametric_layer());
    }

    #[test]
    fn test_need_clamps_without_clamps() {
        let builder = StandardParameterFunctionBuilder::<f32>::new();
        assert!(!builder.need_clamps());
    }

    #[test]
    fn test_need_clamps_with_clamps() {
        let mut builder = StandardParameterFunctionBuilder::<f32>::new();
        builder.with_clamps(0.0, 10.0);
        assert!(builder.need_clamps());
    }

    #[test]
    fn test_builder_fluent_interface() {
        let mut builder = StandardParameterFunctionBuilder::<f32>::new();
        let base = BaseFunction::Constant(ConstantFunction::new(5.0));

        let function = builder
            .with_base_function(base)
            .with_vertical_scaling(2.0)
            .with_horizontal_shift(1.0)
            .with_clamps(0.0, 10.0)
            .get_function();

        assert!(function.is_some());
    }

    #[test]
    fn test_default_builder() {
        let builder = StandardParameterFunctionBuilder::<f32>::default();
        assert!(builder.get_function().is_none());
        assert!(!builder.need_parametric_layer());
        assert!(!builder.need_clamps());
    }
}

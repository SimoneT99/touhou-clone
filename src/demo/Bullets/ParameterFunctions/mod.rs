use bevy::reflect::Reflect;

pub mod BaseFunctions;
use BaseFunctions::*;

pub mod CustomFunctions;
use CustomFunctions::*;

pub mod CompositeFunctions;
use CompositeFunctions::*;

/// Trait for parameter functions used in bullet movement calculations.
///
/// This trait defines methods for evaluating a function and its integral,
pub trait ParameterFunctionCalculation {
    /// Calculates the value of the function at the given input `x`.
    fn get_value(&self, x: f32) -> f32;

    /// Calculates the integral of the function from 0 to `x`.
    fn get_integral(&self, x: f32) -> f32;

    /// Calculates the definite integral of the function from `x_start` to `x_end`.
    ///
    /// By default, this is computed as `get_integral(x_end) - get_integral(x_start)`.
    fn get_integral_between(&self, x_start: f32, x_end: f32) -> f32 {
        return self.get_integral(x_end) - self.get_integral(x_start);
    }
}

#[derive(Reflect)]
pub enum ParameterFunction {
    //Base functions
    BASE_FUNCTION(BaseFunction),
    PARAMETRIC_FUNCTION(ParametricFunction),

    //Composite functions
    CLAMPED_FUNCTION(ClampedFunctionData), // Might be inefficent, to be profiled...

    //CustomFunctions
    CUSTOM(CustomFunctionData),
    CUSTOM_DYN(CustomDynFunctionData),
}

impl Default for ParameterFunction {
    fn default() -> Self {
        ParameterFunction::BASE_FUNCTION(BaseFunction::default())
    }
}

impl ParameterFunction {
    pub fn from_constant(value: f32) -> Self {
        ParameterFunction::BASE_FUNCTION(BaseFunction::Constant(ConstantFunction::new(value)))
    }
}

impl ParameterFunctionCalculation for ParameterFunction {
    fn get_value(&self, x: f32) -> f32 {
        match self {
            //standard functions
            ParameterFunction::BASE_FUNCTION(data) => data.get_value(x),
            ParameterFunction::PARAMETRIC_FUNCTION(data) => data.get_value(x),

            //composite functions
            ParameterFunction::CLAMPED_FUNCTION(data) => data.get_value(x),

            //custom functions
            ParameterFunction::CUSTOM(data) => data.get_value(x),
            ParameterFunction::CUSTOM_DYN(data) => data.get_value(x),
        }
    }

    fn get_integral(&self, x: f32) -> f32 {
        match self {
            //standard functions
            ParameterFunction::BASE_FUNCTION(data) => data.get_integral(x),
            ParameterFunction::PARAMETRIC_FUNCTION(data) => data.get_integral(x),

            //composite functions
            ParameterFunction::CLAMPED_FUNCTION(data) => data.get_integral(x),

            //custom functions
            ParameterFunction::CUSTOM(data) => data.get_integral(x),
            ParameterFunction::CUSTOM_DYN(data) => data.get_integral(x),
        }
    }
}

mod polinomial_function;
use bevy::reflect::Reflect;
pub use polinomial_function::*;

mod exponential_function;
pub use exponential_function::*;

mod trigonometric_functions;
pub use trigonometric_functions::*;

mod logarithmic_function;
pub use logarithmic_function::*;

mod logistic_function;
pub use logistic_function::*;

mod constant_function;
pub use constant_function::*;

mod parametric_function;
pub use parametric_function::*;

use crate::demo::Bullets::ParameterFunctions::ParameterFunctionCalculation;

#[derive(Reflect)]
pub enum BaseFunction{
    Constant(ConstantFunction),
    Polinomial(PolinomialFunction),
    Exponential(ExponentialFunction),
    Trigonometric(TrigonometricFunction),
    Logarithmic(LogarithmicFunction),
    Logistic(LogisticFunction),
}

impl Default for BaseFunction {
    fn default() -> Self {
        BaseFunction::Polinomial(PolinomialFunction::default())
    }
}

impl ParameterFunctionCalculation for BaseFunction {

    fn get_value(&self, x: f32) -> f32 {
        match self {
            BaseFunction::Constant(constant_function) => constant_function.get_value(x),
            BaseFunction::Polinomial(func) => func.get_value(x),
            BaseFunction::Exponential(func) => func.get_value(x),
            BaseFunction::Trigonometric(func) => func.get_value(x),
            BaseFunction::Logarithmic(logarithmic_function) => logarithmic_function.get_value(x),
            BaseFunction::Logistic(logistic_function) => logistic_function.get_value(x),
        }
    }

    fn get_integral(&self, x: f32) -> f32 {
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


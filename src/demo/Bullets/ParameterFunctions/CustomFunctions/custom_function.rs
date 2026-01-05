use bevy::reflect::Reflect;
use bevy::prelude::ReflectDefault;

use crate::demo::Bullets::ParameterFunctions::ParameterFunctionCalculation;

#[derive(Reflect)]
#[reflect(Default)]
pub struct CustomFunctionData{
    #[reflect(ignore)]
    value_function : fn(f32) -> f32,
    #[reflect(ignore)]
    integral_function : fn(f32) -> f32,
}

impl CustomFunctionData {
    pub fn new(value_function: fn(f32) -> f32, integral_function: fn(f32) -> f32) -> Self {
        Self {
            value_function,
            integral_function,
        }
    }
}

impl Default for CustomFunctionData {
    fn default() -> Self {
        Self {
            value_function: |x: f32| x * x,
            integral_function: |x: f32| (1.0/3.0) * x * x * x,
        }
    }
}

impl ParameterFunctionCalculation for CustomFunctionData {

    fn get_value(&self, x: f32) -> f32 {
        return (self.value_function)(x)
    }

    fn get_integral(&self, x: f32) -> f32 {
        return (self.integral_function)(x)
    }
}

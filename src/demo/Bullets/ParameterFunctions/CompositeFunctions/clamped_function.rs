use std::sync::Arc;

use bevy::reflect::Reflect;

use crate::demo::Bullets::ParameterFunctions::{ParameterFunction, ParameterFunctionCalculation};

#[derive(Reflect)]
pub struct ClampedFunctionData {
    #[reflect(ignore)]
    function : Box<ParameterFunction>,

    //limits
    left_bound : f32,
    right_bound : f32,
}


impl ClampedFunctionData {
    pub fn new(function: ParameterFunction, left_bound: f32, right_bound: f32) -> Self {
        if left_bound > right_bound {
            panic!("Left bound must be less than right bound");
        }
        Self {
            function: Box::new(function),
            left_bound,
            right_bound,
        }
    }
}

impl Default for ClampedFunctionData {
    fn default() -> Self {
        Self {
            function: Box::new(ParameterFunction::default()),
            left_bound: 0.0,
            right_bound: 1.0,
        }
    }
}

impl ParameterFunctionCalculation for ClampedFunctionData {

    fn get_value(&self, x: f32) -> f32 {
    // Prima "fermiamo" la x sui bordi, poi chiediamo il valore
        let clamped_input = f32::clamp(x, self.left_bound, self.right_bound);
        return self.function.get_value(clamped_input)
    }

    fn get_integral(&self, x: f32) -> f32 {

        let clamped_x = f32::clamp(x, self.left_bound, self.right_bound);
        let clamped_zero = f32::clamp(0.0, self.left_bound, self.right_bound);

        let left_value = self.function.get_value(self.left_bound);
        let right_value = self.function.get_value(self.right_bound);

        let left_integral = left_value * (f32::min(x, self.left_bound) - f32::min(0.0, self.left_bound));
        let right_integral = right_value * (f32::max(x, self.right_bound) - f32::max(0.0, self.right_bound));
        let middle_integral = self.function.get_integral(clamped_x) - self.function.get_integral(clamped_zero);

        return left_integral + middle_integral + right_integral;
    }
}


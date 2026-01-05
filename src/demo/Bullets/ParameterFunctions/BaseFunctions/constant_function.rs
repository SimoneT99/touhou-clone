use bevy::reflect::Reflect;

use crate::demo::Bullets::ParameterFunctions::ParameterFunctionCalculation;
#[derive(Reflect)]
pub struct ConstantFunction {
    value: f32,
}

impl ConstantFunction {
    pub fn new(value: f32) -> Self {
        Self { value }
    }
}

impl Default for ConstantFunction {
    fn default() -> Self {
        Self { value: 40.0 }
    }
}

impl ParameterFunctionCalculation for ConstantFunction {

    fn get_value(&self, x: f32) -> f32 {
        return self.value;
    }

    fn get_integral(&self, x: f32) -> f32 {
        return self.value * x;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_sets_value() {
        let c = ConstantFunction::new(5.5);
        assert_eq!(c.get_value(0.0), 5.5);
        assert_eq!(c.get_value(100.0), 5.5);
    }

    #[test]
    fn test_default_value() {
        let c = ConstantFunction::default();
        assert_eq!(c.get_value(0.0), 40.0);
    }

    #[test]
    fn test_get_integral() {
        let c = ConstantFunction::new(3.0);
        assert_eq!(c.get_integral(0.0), 0.0);
        assert_eq!(c.get_integral(2.0), 6.0);
        assert_eq!(c.get_integral(-2.0), -6.0);
    }
}

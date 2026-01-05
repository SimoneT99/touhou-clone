use bevy::reflect::Reflect;
use crate::demo::Bullets::ParameterFunctions::ParameterFunctionCalculation;

#[derive(Reflect)]
pub struct ExponentialFunction {
    base: f32,
}

impl ExponentialFunction {
    pub fn new(base: f32) -> Self {
        if base <= 0.0{
            panic!("Base must be greater than 0");
        }
        Self {
            base,
        }
    }
}

impl Default for ExponentialFunction {
    fn default() -> Self {
        Self {
            base: std::f32::consts::E,
        }
    }
}

impl ParameterFunctionCalculation for ExponentialFunction {

    fn get_value(&self, x: f32) -> f32 {
        return self.base.powf(x);
    }

    fn get_integral(&self, x: f32) -> f32 {
        let integral_coefficient = 1.0 / self.base.ln();
        return integral_coefficient * self.base.powf(x);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_panics_on_zero_base() {
        let result = std::panic::catch_unwind(|| ExponentialFunction::new(0.0));
        assert!(result.is_err());
    }

    #[test]
    fn test_new_panics_on_negative_base() {
        let result = std::panic::catch_unwind(|| ExponentialFunction::new(-2.0));
        assert!(result.is_err());
    }

    #[test]
    fn test_get_value_base_e() {
        let exp = ExponentialFunction::default();
        let x = 1.0;
        assert!((exp.get_value(x) - std::f32::consts::E).abs() < 1e-5);
    }

    #[test]
    fn test_get_value_custom_base() {
        let exp = ExponentialFunction::new(2.0);
        assert_eq!(exp.get_value(3.0), 8.0); // 2^3 = 8
        assert_eq!(exp.get_value(0.0), 1.0); // 2^0 = 1
    }

    #[test]
    fn test_get_integral_base_e() {
        let exp = ExponentialFunction::default();
        let x = 1.0;
        // Integrale di e^x è e^x
        assert!((exp.get_integral(x) - std::f32::consts::E).abs() < 1e-5);
    }

    #[test]
    fn test_get_integral_custom_base() {
        let exp = ExponentialFunction::new(2.0);
        let x = 3.0;
        // Integrale di 2^x è (1/ln(2)) * 2^x
        let expected = (1.0 / 2.0_f32.ln()) * 8.0;
        assert!((exp.get_integral(x) - expected).abs() < 1e-5);
    }
}

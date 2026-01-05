use bevy::reflect::Reflect;
use crate::demo::Bullets::ParameterFunctions::ParameterFunctionCalculation;

#[derive(Reflect)]
pub struct LogarithmicFunction {
    base: f32,
}

impl LogarithmicFunction {
    pub fn new(base: f32) -> Self {
        if base <= 0.0 || base == 1.0 {
            panic!("Base must be greater than 0 and not equal to 1");
        }
        Self { base }
    }
}

impl Default for LogarithmicFunction {
    fn default() -> Self {
        Self {
            base: std::f32::consts::E,
        }
    }
}

impl ParameterFunctionCalculation for LogarithmicFunction {
    fn get_value(&self, x: f32) -> f32 {
        if x <= 0.0 {
            panic!("Logarithm undefined for x <= 0");
        }
        x.log(self.base)
    }

    fn get_integral(&self, x: f32) -> f32 {
        if x <= 0.0 {
            panic!("Integral undefined for x <= 0");
        }
        // ∫log_b(x) dx = x*ln(x)/ln(b) - x/ln(b) + C
        let ln_base = self.base.ln();
        (x * x.ln() / ln_base) - (x / ln_base)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_panics_on_zero_base() {
        let result = std::panic::catch_unwind(|| LogarithmicFunction::new(0.0));
        assert!(result.is_err());
    }

    #[test]
    fn test_new_panics_on_one_base() {
        let result = std::panic::catch_unwind(|| LogarithmicFunction::new(1.0));
        assert!(result.is_err());
    }

    #[test]
    fn test_get_value_base_e() {
        let logf = LogarithmicFunction::default();
        let x = std::f32::consts::E;
        assert!((logf.get_value(x) - 1.0).abs() < 1e-5);
    }

    #[test]
    fn test_get_value_custom_base() {
        let logf = LogarithmicFunction::new(2.0);
        assert!((logf.get_value(8.0) - 3.0).abs() < 1e-5); // log2(8) = 3
        assert!((logf.get_value(1.0) - 0.0).abs() < 1e-5); // log2(1) = 0
    }

    #[test]
    #[should_panic]
    fn test_get_value_panics_on_nonpositive_x() {
        let logf = LogarithmicFunction::default();
        logf.get_value(0.0);
    }

    #[test]
    fn test_get_integral_base_e() {
        let logf = LogarithmicFunction::default();
        let x = std::f32::consts::E;
        let expected = std::f32::consts::E * 1.0 - std::f32::consts::E; // e*ln(e) - e = e*1 - e = 0
        assert!((logf.get_integral(x)).abs() < 1e-5);
    }

    #[test]
    fn test_get_integral_custom_base() {
        let logf = LogarithmicFunction::new(2.0);
        let x = 8.0;
        let ln2 = 2.0_f32.ln();
        let expected = (8.0 * 8.0_f32.ln() / ln2) - (8.0 / ln2);
        assert!((logf.get_integral(x) - expected).abs() < 1e-5);
    }

    #[test]
    #[should_panic]
    fn test_get_integral_panics_on_nonpositive_x() {
        let logf = LogarithmicFunction::default();
        logf.get_integral(0.0);
    }
}

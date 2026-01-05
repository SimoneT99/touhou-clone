use bevy::reflect::Reflect;
use crate::demo::Bullets::ParameterFunctions::ParameterFunctionCalculation;


///Logistic function struct
///Eventually this could be an enum for different sigmoid functions
#[derive(Reflect)]
pub struct LogisticFunction();

impl LogisticFunction {
    pub fn new() -> Self {
        Self()
    }
}

impl Default for LogisticFunction {
    fn default() -> Self {
        Self::new()
    }
}

impl ParameterFunctionCalculation for LogisticFunction {

    fn get_value(&self, x: f32) -> f32 {
        1.0 / (1.0 + (-x).exp())
    }

    fn get_integral(&self, x: f32) -> f32 {
        let exp_neg_x = (-x).exp();
        (x - exp_neg_x.ln()) / (1.0 + exp_neg_x)
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_value_at_zero() {
        let f = LogisticFunction::new();
        assert!((f.get_value(0.0) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn test_get_value_at_positive() {
        let f = LogisticFunction::new();
        assert!(f.get_value(10.0) > 0.999);
    }

    #[test]
    fn test_get_value_at_negative() {
        let f = LogisticFunction::new();
        assert!(f.get_value(-10.0) < 0.001);
    }

    #[test]
    fn test_get_integral_at_zero() {
        let f = LogisticFunction::new();
        let val = f.get_integral(0.0);
        // Valore atteso calcolato numericamente
        assert!((val - 0.0).abs() < 1e-6);
    }

    #[test]
    fn test_get_integral_at_positive() {
        let f = LogisticFunction::new();
        let val = f.get_integral(2.0);
        // Valore atteso calcolato numericamente
        assert!(val > 1.0);
    }

    #[test]
    fn test_get_integral_at_negative() {
        let f = LogisticFunction::new();
        let val = f.get_integral(-2.0);
        // Valore atteso calcolato numericamente
        assert!(val < -1.0);
    }
}

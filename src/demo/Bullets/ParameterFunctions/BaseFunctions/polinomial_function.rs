use bevy::reflect::Reflect;

use crate::demo::Bullets::ParameterFunctions::ParameterFunctionCalculation;

#[derive(Reflect)]
pub struct PolinomialFunction{
    grade : i32,
}

impl PolinomialFunction {
    pub fn new(grade: i32) -> Self {
        Self {
            grade,
        }
    }
}

impl Default for PolinomialFunction {
    fn default() -> Self {
        Self {
            grade: 1,
        }
    }
}


impl ParameterFunctionCalculation for PolinomialFunction {

    fn get_value(&self, x: f32) -> f32 {
        return x.powi(self.grade);
    }

    fn get_integral(&self, x: f32) -> f32 {
        return x.powi(self.grade + 1) / ((self.grade + 1) as f32);
    }
}


///Tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_value_grade_1() {
        let poly = PolinomialFunction::new(1);
        assert_eq!(poly.get_value(2.0), 2.0);
        assert_eq!(poly.get_value(-3.0), -3.0);
    }

    #[test]
    fn test_get_value_grade_2() {
        let poly = PolinomialFunction::new(2);
        assert_eq!(poly.get_value(3.0), 9.0);
        assert_eq!(poly.get_value(-2.0), 4.0);
    }

    #[test]
    fn test_get_integral_grade_1() {
        let poly = PolinomialFunction::new(1);
        // Integrale di x è x^2/2
        assert_eq!(poly.get_integral(2.0), 2.0);
        assert_eq!(poly.get_integral(-2.0), 2.0);
    }

    #[test]
    fn test_get_integral_grade_2() {
        let poly = PolinomialFunction::new(2);
        // Integrale di x^2 è x^3/3
        assert_eq!(poly.get_integral(3.0), 9.0);
        assert_eq!(poly.get_integral(-3.0), -9.0);
    }
}

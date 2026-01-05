use bevy::reflect::Reflect;
use crate::demo::Bullets::ParameterFunctions::{BaseFunction, ParameterFunctionCalculation};

///Structure holding the base parameters for function calculations
///TODO: a builder interface to easily create modified versions of base parameters;
#[derive(Reflect)]
pub(super) struct BaseFunctionParameters {
    vertical_scale: f32,
    horizontal_scale: f32,
    horizontal_shift: f32,
    vertical_shift: f32,
}

impl BaseFunctionParameters {
    ///Applies the base parameters to the given input x and returns the modified value
    pub fn new(
        vertical_scale: f32,
        horizontal_scale: f32,
        horizontal_shift: f32,
        vertical_shift: f32,
    ) -> Self {
        Self {
            vertical_scale,
            horizontal_scale,
            horizontal_shift,
            vertical_shift,
        }
    }

    //getter and setters

    pub fn get_vertical_scale(&self) -> f32 {
        self.vertical_scale
    }

    pub fn get_horizontal_scale(&self) -> f32 {
        self.horizontal_scale
    }

    pub fn get_horizontal_shift(&self) -> f32 {
        self.horizontal_shift
    }

    pub fn get_vertical_shift(&self) -> f32 {
        self.vertical_shift
    }

    pub fn set_vertical_scale(&mut self, scale: f32) {
        self.vertical_scale = scale;
    }

    pub fn set_horizontal_scale(&mut self, scale: f32) {
        self.horizontal_scale = scale;
    }

    pub fn set_horizontal_shift(&mut self, shift: f32) {
        self.horizontal_shift = shift;
    }

    pub fn set_vertical_shift(&mut self, shift: f32) {
        self.vertical_shift = shift;
    }
}

impl Default for BaseFunctionParameters {
    fn default() -> Self {
        Self {
            vertical_scale: 1.0,
            horizontal_scale: 1.0,
            horizontal_shift: 0.0,
            vertical_shift: 0.0,
        }
    }
}



//Parametric function

#[derive(Reflect)]
pub struct ParametricFunction {
    base_function: BaseFunction,
    parameters: BaseFunctionParameters,
}

impl ParametricFunction {
    pub fn new(base_function: BaseFunction, parameters: BaseFunctionParameters) -> Self {
        Self {
            base_function,
            parameters,
        }
    }

    fn modify_x(&self, x: f32) -> f32 {
        return self.parameters.get_horizontal_scale()
            * (x - self.parameters.get_horizontal_shift());
    }
}

impl Default for ParametricFunction {
    fn default() -> Self {
        Self {
            base_function: BaseFunction::default(),
            parameters: BaseFunctionParameters::default(),
        }
    }
}

impl ParameterFunctionCalculation for ParametricFunction {
    fn get_value(&self, x: f32) -> f32 {
        let modified_x = self.modify_x(x);
        let base_value = self.base_function.get_value(modified_x);

        return self.parameters.get_vertical_scale() * base_value
            + self.parameters.get_vertical_shift();
    }

    fn get_integral(&self, x: f32) -> f32 {
        let modified_x = self.modify_x(x);
        let base_integral = self.base_function.get_integral(modified_x);

        return (self.parameters.get_vertical_scale() / self.parameters.get_horizontal_scale())
            * base_integral
            + self.parameters.get_vertical_shift() * x;
    }
}

#[cfg(test)]
mod tests {
    use bevy::asset::ron::value;

    use crate::demo::Bullets::ParameterFunctions::BaseFunctions::PolinomialFunction;

    use super::*;

    #[test]
    fn test_base_function_parameters_new() {
        let params = BaseFunctionParameters::new(2.0, 3.0, 1.0, 0.5);
        assert_eq!(params.get_vertical_scale(), 2.0);
        assert_eq!(params.get_horizontal_scale(), 3.0);
        assert_eq!(params.get_horizontal_shift(), 1.0);
        assert_eq!(params.get_vertical_shift(), 0.5);
    }

    #[test]
    fn test_base_function_parameters_default() {
        let params = BaseFunctionParameters::default();
        assert_eq!(params.get_vertical_scale(), 1.0);
        assert_eq!(params.get_horizontal_scale(), 1.0);
        assert_eq!(params.get_horizontal_shift(), 0.0);
        assert_eq!(params.get_vertical_shift(), 0.0);
    }

    #[test]
    fn test_base_function_parameters_setters() {
        let mut params = BaseFunctionParameters::default();
        params.set_vertical_scale(2.5);
        params.set_horizontal_scale(1.5);
        params.set_horizontal_shift(3.0);
        params.set_vertical_shift(4.0);

        assert_eq!(params.get_vertical_scale(), 2.5);
        assert_eq!(params.get_horizontal_scale(), 1.5);
        assert_eq!(params.get_horizontal_shift(), 3.0);
        assert_eq!(params.get_vertical_shift(), 4.0);
    }

    #[test]
    fn test_parametric_function_identity() {
        let params = BaseFunctionParameters::default(); //assume default parameters is identity
        let injected_function = BaseFunction::default();
        let unmodified_value = injected_function.get_value(5.0);
        let unmodified_integral = injected_function.get_integral(5.0);
        let func = ParametricFunction::new(BaseFunction::default(), params);

        assert_eq!(func.get_integral(5.0), unmodified_integral);
        assert_eq!(func.get_value(5.0), unmodified_value);
    }

    #[test]
    fn test_parametric_function_calculation() {

        let mut params = BaseFunctionParameters::new(5.0, 6.0, 7.0, 8.0);
        let injected_function = BaseFunction::Polinomial(
            PolinomialFunction::new(3)
        );

        let func = ParametricFunction::new(injected_function, params);
        let x = 3.0;

        let value = func.get_value(x);
        let integral = func.get_integral(x);

        assert_eq!(value, -69112.0);
        assert_eq!(integral, 69144.0);
    }
}

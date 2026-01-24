use bevy_math::Vec2;
use parameter_function::ParameterFunctions::{ParameterFunction, ParameterFunctionCalculation};

use crate::pattern_library::{BidimensionalPattern, PatternParameters};

pub struct EllipsalPattern {
    a: ParameterFunction<f32>,
    b: ParameterFunction<f32>,
    parameters: PatternParameters,
}

impl EllipsalPattern {
    pub fn new(a: ParameterFunction<f32>, b: ParameterFunction<f32>, parameters: PatternParameters) -> Self {
        EllipsalPattern { a, b, parameters }
    }

    pub(super) fn get_a(&self) -> &ParameterFunction<f32> {
        return &self.a;
    }

    pub(super) fn set_a(&mut self, a: ParameterFunction<f32>) {
        self.a = a;
    }

    pub(super) fn get_b(&self) -> &ParameterFunction<f32> {
        return &self.b;
    }

    pub(super) fn set_b(&mut self, b: ParameterFunction<f32>) {
        self.b = b;
    }
}

impl BidimensionalPattern for EllipsalPattern {

    fn get_polar_coordinates(&self, time: f32) -> Vec2 {
        let a = self.a.get_value(time).unwrap_or(0.0);
        let b = self.b.get_value(time).unwrap_or(0.0);
        let theta = self.parameters.frequency().get_integral(time).unwrap_or(0.0) + self.parameters.phase().get_value(time).unwrap_or(0.0);

        let cos_theta = theta.cos();
        let sin_theta = theta.sin();

        let left = b * cos_theta;
        let right = a * sin_theta;

        let denominator = (left*left + right*right).sqrt(); //sqrt is slow...
        let r = (a * b) / denominator;

        Vec2::new(r, theta)
    }

    fn get_parameters(&self) -> &PatternParameters {
        &self.parameters
    }

    fn get_mut_parameters(&mut self) -> &mut PatternParameters {
        &mut self.parameters
    }
}

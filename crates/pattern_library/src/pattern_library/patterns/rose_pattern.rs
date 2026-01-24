use bevy_math::Vec2;
use parameter_function::ParameterFunctions::{ParameterFunction, ParameterFunctionCalculation};
use crate::pattern_library::{BidimensionalPattern, PatternParameters};

pub struct RosePattern{
    n: ParameterFunction<f32>,
    parameters : PatternParameters,
}

impl RosePattern{
    pub fn new(n: ParameterFunction<f32>, parameters: PatternParameters) -> Self{
        RosePattern{
            n,
            parameters
        }
    }

    pub(super) fn get_n(&self) -> &ParameterFunction<f32> {
        return &self.n;
    }

    pub(super) fn set_n(&mut self, n: ParameterFunction<f32>){
        self.n = n;
    }
}

impl BidimensionalPattern for RosePattern{
    fn get_polar_coordinates(&self, time: f32) -> Vec2 {
        let amplitude = self.parameters.amplitude().get_value(time).unwrap_or(0.0);
        let phase = self.parameters.phase().get_value(time).unwrap_or(0.0);
        let angle = self.parameters.frequency().get_integral(time).unwrap_or(0.0) + phase;
        let n = self.n.get_value(time).unwrap_or(0.0);
        let radius = (n * angle).sin(); //note: if both depend on time, the pattern will break, therefore one of them must be a constant
        return Vec2::new(amplitude * radius, angle);
    }

    fn get_parameters(&self) -> &PatternParameters {
        &self.parameters
    }

    fn get_mut_parameters(&mut self) -> &mut PatternParameters {
        &mut self.parameters
    }
}

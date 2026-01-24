use bevy_math::Vec2;
use parameter_function::ParameterFunctions::ParameterFunctionCalculation;
use crate::pattern_library::{BidimensionalPattern, PatternParameters};

pub struct CircularPattern{
    parameters : PatternParameters,
}

impl CircularPattern{
    pub fn new(parameters: PatternParameters) -> Self{
        CircularPattern{
            parameters,
        }
    }
}

impl Default for CircularPattern {
    fn default() -> Self {
        CircularPattern{
            parameters: PatternParameters::default(),
        }
    }
}

impl BidimensionalPattern for CircularPattern{
    fn get_polar_coordinates(&self, time: f32) -> Vec2 {
        let amplitude = self.parameters.amplitude().get_value(time).unwrap_or(0.0);
        let phase = self.parameters.phase().get_value(time).unwrap_or(0.0);
        let angle = self.parameters.frequency().get_integral(time).unwrap_or(0.0) + phase;
        return Vec2::new(amplitude, angle);
    }

    fn get_parameters(&self) -> &PatternParameters {
        &self.parameters
    }

    fn get_mut_parameters(&mut self) -> &mut PatternParameters {
        &mut self.parameters
    }
}

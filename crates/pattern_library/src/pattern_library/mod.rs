use bevy_math::Vec2;
use parameter_function::ParameterFunctions::{ParameterFunction};

use crate::pattern_library::{patterns::circular_pattern};

pub mod patterns;

pub trait BidimensionalPattern {
    fn get_polar_coordinates(&self, time: f32) -> Vec2;
    fn get_vector(&self, time: f32) -> Vec2{
        let polar = self.get_polar_coordinates(time);
        let r = polar.x;
        let angle = polar.y;
        let x = r * f32::cos(angle);
        let y = r * f32::sin(angle);
        return Vec2::new(x, y);
    }

    fn get_parameters(&self) -> &PatternParameters;
    fn get_mut_parameters(&mut self) -> &mut PatternParameters;
}

pub struct PatternParameters {
    amplitude: ParameterFunction<f32>,
    frequency: ParameterFunction<f32>,
    phase: ParameterFunction<f32>,
}

impl PatternParameters {
    pub fn new(
        amplitude: ParameterFunction<f32>,
        frequency: ParameterFunction<f32>,
        phase: ParameterFunction<f32>,
    ) -> Self {
        Self {
            amplitude,
            frequency,
            phase,
        }
    }

    pub fn amplitude(&self) -> &ParameterFunction<f32> {
        return &self.amplitude;
    }

    pub fn frequency(&self) -> &ParameterFunction<f32> {
        return &self.frequency;
    }

    pub fn phase(&self) -> &ParameterFunction<f32> {
        return &self.phase;
    }


    pub fn set_amplitude(&mut self, amplitude: ParameterFunction<f32>) {
        self.amplitude = amplitude;
    }

    pub fn set_frequency(&mut self, frequency: ParameterFunction<f32>) {
        self.frequency = frequency;
    }

    pub fn set_phase(&mut self, phase: ParameterFunction<f32>) {
        self.phase = phase;
    }
}


impl Default for PatternParameters {
    fn default() -> Self {
        Self {
            amplitude: ParameterFunction::default(),
            frequency: ParameterFunction::default(),
            phase: ParameterFunction::default(),
        }
    }
}

pub enum PatternsCartesian{
    Circular(patterns::circular_pattern::CircularPattern),
    Ellipsal(patterns::ellipsal_pattern::EllipsalPattern),
    LemniscateBernulli(patterns::lemniscate_bernulli_pattern::LemniscateBernulliPattern),
    Rose(patterns::rose_pattern::RosePattern),
    Hearth(patterns::hearth_pattern::HearthPattern),
}

impl BidimensionalPattern for PatternsCartesian{
    fn get_polar_coordinates(&self, time: f32) -> Vec2 {
        match self {
            PatternsCartesian::Circular(pattern) => pattern.get_polar_coordinates(time),
            PatternsCartesian::Ellipsal(pattern) => pattern.get_polar_coordinates(time),
            PatternsCartesian::LemniscateBernulli(pattern) => pattern.get_polar_coordinates(time),
            PatternsCartesian::Rose(pattern) => pattern.get_polar_coordinates(time),
            PatternsCartesian::Hearth(pattern) => pattern.get_polar_coordinates(time),
        }
    }

    fn get_vector(&self, time: f32) -> Vec2 {
        match self {
            PatternsCartesian::Circular(pattern) => pattern.get_vector(time),
            PatternsCartesian::Ellipsal(pattern) => pattern.get_vector(time),
            PatternsCartesian::LemniscateBernulli(pattern) => pattern.get_vector(time),
            PatternsCartesian::Rose(pattern) => pattern.get_vector(time),
            PatternsCartesian::Hearth(pattern) => pattern.get_vector(time),
        }
    }

    fn get_parameters(&self) -> &PatternParameters {
        return match self {
            PatternsCartesian::Circular(pattern) => pattern.get_parameters(),
            PatternsCartesian::Ellipsal(pattern) => pattern.get_parameters(),
            PatternsCartesian::LemniscateBernulli(pattern) => pattern.get_parameters(),
            PatternsCartesian::Rose(pattern) => pattern.get_parameters(),
            PatternsCartesian::Hearth(pattern) => pattern.get_parameters(),
        }
    }

    fn get_mut_parameters(&mut self) -> &mut PatternParameters {
        return match self {
            PatternsCartesian::Circular(pattern) => pattern.get_mut_parameters(),
            PatternsCartesian::Ellipsal(pattern) => pattern.get_mut_parameters(),
            PatternsCartesian::LemniscateBernulli(pattern) => pattern.get_mut_parameters(),
            PatternsCartesian::Rose(pattern) => pattern.get_mut_parameters(),
            PatternsCartesian::Hearth(pattern) => pattern.get_mut_parameters(),
        }
    }


}

impl Default for PatternsCartesian{
    fn default() -> Self {
        PatternsCartesian::Circular(
            circular_pattern::CircularPattern::new(
                PatternParameters::default()
        ))
    }
}

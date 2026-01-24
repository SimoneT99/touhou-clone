use bevy_math::Vec2;

use crate::{BidimensionalPattern, pattern_library::PatternParameters};

// Represents different kinds of heart patterns, see: https://mathworld.wolfram.com/HeartCurve.html
pub enum HeartPaternKind {
    One,
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
}

pub struct HearthPattern {
    kind: HeartPaternKind,
    parameters: PatternParameters,
}

impl HearthPattern {
    fn new(kind: HeartPaternKind) -> Self {
        HearthPattern { kind, parameters: PatternParameters::default() }
    }
}

impl BidimensionalPattern for HearthPattern {
    fn get_polar_coordinates(&self, time: f32) -> Vec2 {
        panic!("Not implemented yet");
    }

    fn get_vector(&self, time: f32) -> Vec2 {
        panic!("Not implemented yet");
    }

    fn get_parameters(&self) -> &PatternParameters {
        &self.parameters
    }

    fn get_mut_parameters(&mut self) -> &mut PatternParameters {
        &mut self.parameters
    }
}

use bevy::prelude::*;

use crate::demo::Bullets::{
    BaseMovements::BulletMovement,
    ParameterFunctions::{ParameterFunction, ParameterFunctionCalculation}
};

/**
 * Component that defines an armonic movement for projectiles.
 */
#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct HarmonicMovement {
    axis: Vec2, //perpendicular direction of the movement

    amplitude: ParameterFunction,
    pulse: ParameterFunction,
    phase: ParameterFunction,
}

impl HarmonicMovement {
    pub fn new(
        axis: Vec2,

        amplitude: ParameterFunction,
        pulse: ParameterFunction,
        phase: ParameterFunction,
    ) -> Self {
        Self {
            axis: axis.normalize(),

            amplitude,
            pulse,
            phase,
        }
    }

    pub fn get_direction(&self) -> Vec2 {
        return Vec2::new(-self.axis.y, self.axis.x);
    }

    pub fn get_axis(&self) -> Vec2 {
        return self.axis;
    }

    pub fn set_axis(&mut self, axis: Vec2) {
        self.axis = axis.normalize();
    }
}

impl Default for HarmonicMovement {
    fn default() -> Self {
        Self {
            axis: Vec2::ZERO,

            amplitude: ParameterFunction::default(),
            pulse: ParameterFunction::default(),
            phase: ParameterFunction::default(),
        }
    }
}

impl BulletMovement for HarmonicMovement {
    fn calculate_position(&self, time: f32) -> Vec2 {
        let pulse = self.pulse.get_integral(time);
        let amplitude = self.amplitude.get_value(time);
        let phase = self.phase.get_value(time);

        let displacement = amplitude.unwrap() * f32::sin(pulse.unwrap() + phase.unwrap()); // Note: here error handling
        return self.get_direction() * displacement;
    }
}

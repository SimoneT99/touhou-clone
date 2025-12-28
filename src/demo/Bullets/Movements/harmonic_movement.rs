use bevy::prelude::*;

use crate::demo::Bullets::{Speed::SpeedType, components::{Bullet, ComponentAccumulator}};

/**
 * Component that defines an armonic movement for projectiles.
 */
#[derive(Component)]
pub struct HarmonicMovement {
    axis: Vec2, //perpendicular direction of the movement

    amplitude: f32,
    pulse: SpeedType, //tecnically this is the speed of the movement...
    phase: f32,

    //support variables
    elapsed: Option<f32>,
}

impl HarmonicMovement {
    pub fn new(
        axis: Vec2,
        amplitude: f32,

        pulse: SpeedType,

        phase: f32,
        elapsed: Option<f32>,
    ) -> Self {
        Self {
            axis: axis.normalize(),

            amplitude,
            pulse,
            phase,

            elapsed
        }
    }

    pub fn calculate_delta_movement(&mut self, delta_time: f32) -> Vec2 {
        let time = match self.elapsed {
            None => delta_time,
            Some(elapsed) => elapsed + delta_time,
        };
        let direction = self.get_direction();
        let factor: f32 = self.amplitude * f32::sin(self.pulse.calculate_speed(delta_time) * time + self.phase);
        self.elapsed = Some(time);
        return direction * factor;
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

    pub fn set_amplitude(&mut self, amplitude: f32) {
        self.amplitude = amplitude;
    }

    pub fn get_amplitude(&self) -> f32 {
        return self.amplitude;
    }

    pub fn set_phase(&mut self, phase: f32) {
        self.phase = phase;
    }

    pub fn get_phase(&self) -> f32 {
        return self.phase;
    }
}

impl Default for HarmonicMovement {
    fn default() -> Self {
        Self {
            axis: Vec2::ZERO,

            amplitude: 1.0,
            pulse: SpeedType::default(),
            phase: 1.0,

            elapsed: Option::None,
        }
    }
}

/**
 * Component that defines an armonic movement for projectiles.
 */

pub fn harmonic_movement_system(
    time: Res<Time>, //Game time
    controller_query: Query<(&mut HarmonicMovement, &mut ComponentAccumulator), With<Bullet>>,
) {
    for (mut harmonic_movement, mut accumulator) in controller_query {
        let movement: Vec2 = harmonic_movement.calculate_delta_movement(time.delta_secs());
        accumulator.add_component(movement);
    }
}

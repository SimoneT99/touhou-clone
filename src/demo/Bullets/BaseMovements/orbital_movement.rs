use bevy::{prelude::*};

use crate::demo::Bullets::{
    BaseMovements::BulletMovement, ParameterFunctions::{ParameterFunction, ParameterFunctionCalculation}, components::{Bullet, ComponentAccumulator}
};

#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct OrbitalMovement {
    // Parameters
    angular_speed: ParameterFunction, // Radians per second, positive is counter-clockwise
    radius: ParameterFunction,

    // Starging state
    shift: f32,
    base_radius: f32,
}

impl OrbitalMovement {

    pub fn new(angular_speed: ParameterFunction, radius: ParameterFunction, shift: f32, base_radius: f32) -> Self {
        Self {
            angular_speed,
            radius,
            shift,
            base_radius
        }
    }

    pub fn from_center_and_position(angular_speed: ParameterFunction,
            radius: ParameterFunction,
            center: Vec2,
            starting_position: Vec2) -> Self {
        let base_radius = f32::abs((starting_position - center).length());
        let shift = f32::atan2(starting_position.y - center.y, starting_position.x - center.x);
        Self {
            angular_speed,
            radius,
            shift,
            base_radius,
        }
    }

    pub fn from_radius_direction(
        angular_speed: ParameterFunction,
        radius: ParameterFunction,
        direction: Vec2, //center -> position
    ) -> Self {
        let normalized_direction = direction.normalize();
        let shift = f32::atan2(normalized_direction.y, normalized_direction.x);

        Self {
            angular_speed,
            radius,

            shift,
            base_radius: 0.0,
        }
    }
}


impl BulletMovement for OrbitalMovement {
    fn calculate_position(&self, time: f32) -> Vec2 {
        let radius = self.radius.get_value(time).unwrap() + self.base_radius; // Note: here error handling
        let alpha = self.shift + self.angular_speed.get_integral(time).unwrap(); // Note: here error handling

        let x = radius * f32::cos(alpha);
        let y = radius * f32::sin(alpha);

        return Vec2::new(x, y);
    }
}

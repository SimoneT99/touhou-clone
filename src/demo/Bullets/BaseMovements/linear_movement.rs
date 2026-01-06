use bevy::{prelude::*};
use crate::demo::Bullets::{BaseMovements::BulletMovement, ParameterFunctions::{ParameterFunction, ParameterFunctionCalculation}, components::{Bullet, ComponentAccumulator}};

#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct LinearMovement {
    direction: Vec2,
    speed: ParameterFunction,
}

impl LinearMovement {

    pub fn new(direction: Vec2, speed: ParameterFunction) -> Self {
        Self {
            direction: direction.normalize(),
            speed,
        }
    }

    pub fn get_direction(&self) -> Vec2 {
        return self.direction;
    }

    pub fn set_direction(&mut self, direction: Vec2) {
        self.direction = direction.normalize();
    }
}

impl Default for LinearMovement {
    fn default() -> Self {
        Self {
            direction: Vec2::ZERO,
            speed: ParameterFunction::default(),
        }
    }
}

impl BulletMovement for LinearMovement {
    fn calculate_position(&self, time: f32) -> Vec2 {
        return self.direction * self.speed.get_integral(time).unwrap(); // Note: here error handling
    }
}

use bevy::{prelude::*};
use crate::demo::Bullets::{Speed::SpeedType, components::{Bullet, ComponentAccumulator}};

#[derive(Component)]
pub struct LinearProjectileMovement {
    direction: Vec2,
    speed: SpeedType,
}

impl LinearProjectileMovement {

    pub fn new(direction: Vec2, speed: SpeedType) -> Self {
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

    pub fn get_speed(&mut self) -> &mut SpeedType {
        return &mut self.speed;
    }

    pub fn calculate_delta_movement(&mut self, delta_time: f32) -> Vec2 {
        let speed = self.speed.calculate_speed(delta_time);
        self.direction * speed * delta_time
    }
}

impl Default for LinearProjectileMovement {
    fn default() -> Self {
        Self {
            direction: Vec2::ZERO,
            speed: SpeedType::default(),
        }
    }
}

pub fn linear_movement_system(
    time: Res<Time>,
    controller_query: Query<(&mut LinearProjectileMovement, &mut ComponentAccumulator), With<Bullet>>,
) {
    for (mut linear_movement, mut accumulator) in controller_query {
        let movement = linear_movement.calculate_delta_movement(time.delta_secs());
        accumulator.add_component(movement);
    }
}

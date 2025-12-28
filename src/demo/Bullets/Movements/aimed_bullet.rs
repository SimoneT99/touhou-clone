use bevy::prelude::*;
use crate::demo::Bullets::components::{Bullet, ComponentAccumulator};

#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct AimedBulletMovement {
    target: Option<Entity>, //perpendicular direction of the movement
    speed: f32,
}

impl AimedBulletMovement {
    pub fn new(target: Option<Entity>, speed: f32) -> Self {
        Self {
            target,
            speed,
        }
    }

    pub fn get_target(&self) -> Option<Entity> {
        return self.target;
    }

    pub fn set_target(&mut self, target: Option<Entity>) {
        self.target = target;
    }

    pub fn get_speed(&self) -> f32 {
        return self.speed;
    }

    pub fn set_speed(&mut self, speed: f32) {
        self.speed = speed;
    }
}

impl Default for AimedBulletMovement {
    fn default() -> Self {
        Self {
            target: None,
            speed: 1.0,
        }
    }
}


pub fn aimed_bullet_movement_system(
    time: Res<Time>,
    target_query: Query<&Transform>,
    controller_query: Query<(&AimedBulletMovement, &Transform, &mut ComponentAccumulator), With<Bullet>>,
) {
    for (aimed_movement, bullet_transform, mut accumulator) in controller_query {
        if let Some(target_entity) = aimed_movement.get_target() {
            if let Ok(target_transform) = target_query.get(target_entity) {
                let direction = (target_transform.translation - bullet_transform.translation).truncate().normalize();
                let movement = direction * time.delta_secs() * aimed_movement.get_speed();
                accumulator.add_component(movement);
            }
        }
    }
}

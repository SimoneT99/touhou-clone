use bevy::prelude::*;

use crate::demo::Bullets::components::{Bullet, ComponentAccumulator};

#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct FollowMovement {
    // Parameters
    target: Option<Entity>,

    //latest position
    latest_target_position: Option<Vec2>,
}

impl FollowMovement {
    pub fn new(target: Option<Entity>) -> Self {
        Self {
            target,
            latest_target_position: None,
        }
    }

    pub fn get_target(&self) -> Option<Entity> {
        self.target
    }

    pub fn set_target(&mut self, target: Option<Entity>) {
        self.target = target;
        self.latest_target_position = None;
    }

    pub fn calculate(&mut self, new_position: Vec2) -> Vec2 {
        if self.latest_target_position.is_none() {
            self.latest_target_position = Some(new_position);
            return Vec2::ZERO;
        }
        let delta = new_position - self.latest_target_position.unwrap();
        self.latest_target_position = Some(new_position);
        return delta;
    }
}

pub fn follow_movement_system(
    time: Res<Time>,
    target_query: Query<&Transform>,
    controller_query: Query<(&mut FollowMovement, &mut ComponentAccumulator), With<Bullet>>,
) {
    for (mut follow_movement, mut accumulator) in controller_query {
        match follow_movement.get_target() {
            None => continue,
            Some(target) => {
                if let Ok(target_transform) = target_query.get(target) {
                    accumulator.add_component(
                        follow_movement.calculate(target_transform.translation.truncate()),
                    );
                }
            }
        }
    }
}

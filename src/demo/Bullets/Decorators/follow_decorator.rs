use crate::demo::Bullets::components::Bullet;
use bevy::prelude::*;


//Ensures that the object equipped with this decorator follows the target entity along the specified components.
#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct FollowDecorator {
    // Parameters
    target: Option<Entity>,

    x_component: bool,
    y_component: bool,
}

impl FollowDecorator {
    pub fn new(target: Option<Entity>, x_component: bool, y_component: bool) -> Self {
        Self {
            target,
            x_component,
            y_component,
        }
    }

    pub fn get_target(&self) -> Option<Entity> {
        self.target
    }

    pub fn set_target(&mut self, target: Option<Entity>) {
        self.target = target;
    }

    pub fn get_delta_movement(&self,
        object_position: Vec2,
        target_position: Vec2,
        delta_time: f32 //unused for now
    ) -> Vec2 {
        let mut result = Vec2::ZERO;

        if self.x_component {
            result.x = target_position.x - object_position.x;
        }

        if self.y_component {
            result.y = target_position.y - object_position.y;
        }

        return result;
    }
}

impl Default for FollowDecorator {
    fn default() -> Self {
        Self {
            target: None,
            x_component: true,
            y_component: true,
        }
    }
}

pub fn follow_movement_system(
    time: Res<Time>,
    target_query: Query<&Transform>,
    mut controller_query: Query<(&mut FollowDecorator, &mut Transform), With<Bullet>>,
) {
    for (follow_decorator, mut bullet_transform) in controller_query.iter_mut() {
        let target = follow_decorator.get_target();
        if target.is_none() {
            continue;
        }

        let target_entity = target_query.get(target.unwrap());
        if target_entity.is_err() {
            continue;
        }

        let translation = follow_decorator.get_delta_movement(
            bullet_transform.translation.truncate(),
            target_entity.unwrap().translation.truncate(),
            time.delta_secs()
        );

        bullet_transform.translation.x += translation.x;
        bullet_transform.translation.y += translation.y;
    }
}

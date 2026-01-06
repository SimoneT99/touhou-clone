use crate::demo::Bullets::components::Bullet;
use bevy::math::Vec2;
use bevy::prelude::*;

///Ensures that the object equipped with this decorator rotates to face the target entity, with an optional degree shift correction (in radians).
#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct TargetDecorator {
    target: Option<Entity>,
    shift_degree: f32,
}

impl TargetDecorator {
    pub fn new(target: Option<Entity>, shift_degree: f32) -> Self {
        Self {
            target,
            shift_degree,
        }
    }

    pub fn get_target(&self) -> Option<Entity> {
        return self.target;
    }

    pub fn set_target(&mut self, target: Option<Entity>) {
        self.target = target;
    }

    pub fn get_degree(
        &self,
        bullet_facing_direction: Vec2,
        target_relative_direction: Vec2,
        delta_time: f32 //unused for now
    ) -> f32 {
        let base_angle = bullet_facing_direction
            .angle_to(target_relative_direction)
            .to_radians();
        return base_angle + self.shift_degree;
    }
}


impl Default for TargetDecorator {
    fn default() -> Self {
        Self {
            target: None,
            shift_degree: 0.0,
        }
    }
}

pub fn target_decorator_system(
    time: Res<Time>,
    target_query: Query<&Transform>,
    mut query: Query<(&TargetDecorator, &mut Transform), With<Bullet>>,
) {
    for (target_decorator, mut bullet_transform) in query.iter_mut() {
        let target = target_decorator.get_target();
        if target.is_none() {
            continue;
        }

        let target_entity = target_query.get(target.unwrap());
        if target_entity.is_err() {
            continue;
        }

        let rotation = target_decorator.get_degree(
            target_entity.unwrap().translation.truncate() - bullet_transform.translation.truncate(),
            (bullet_transform.rotation * Vec3::Y).truncate(),
            time.delta_secs()
        );

        bullet_transform.rotate(Quat::from_rotation_z(rotation));
    }
}

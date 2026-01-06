use bevy::{prelude::*};

use crate::{AppSystems, demo::Bullets::BulletSystems};

pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (
            bullet_lifetime_system
        )
            .in_set(AppSystems::Update)
            .in_set(BulletSystems::Setup)
    );
}

#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct BulletLifetime{
    timer: f32,
}

impl BulletLifetime{

    pub fn new(time: f32) -> Self{
        Self{
            timer: time,
        }
    }

    pub fn get_time(&self) -> f32{
        return self.timer;
    }

    pub fn reset(&mut self){
        self.timer = 0.0;
    }

    pub fn advance(&mut self, delta: f32){
        self.timer += delta;
    }
}

impl Default for BulletLifetime{
    fn default() -> Self{
        Self{
            timer: 0.0,
        }
    }
}

fn bullet_lifetime_system(
    time: Res<Time>,
    mut query: Query<&mut BulletLifetime>,
) {
    for mut lifetime in query.iter_mut() {
        lifetime.advance(time.delta_secs());
    }
}

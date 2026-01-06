use bevy::{prelude::*};
use crate::demo::Bullets::components::{Bullet, ComponentAccumulator};

#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct MovementMixerData {
    clamp_factor: f32,
}

impl MovementMixerData {
    pub fn new(clamp_factor: f32) -> Self {
        Self { clamp_factor }
    }
}

impl Default for MovementMixerData {
    fn default() -> Self {
        Self { clamp_factor: 0.5 }
    }
}

pub fn mixing_system(
    time: Res<Time>,
    mixer_query: Query<(&MovementMixerData, &mut ComponentAccumulator), With<Bullet>>,
) {
    for (mixer, mut accumulator) in mixer_query {
        if accumulator.get_result().length() / time.delta_secs() < mixer.clamp_factor {
            accumulator.set_to_zero();
        }
    }
}

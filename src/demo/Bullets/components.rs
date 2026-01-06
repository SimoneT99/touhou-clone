use std::default;

use bevy::prelude::*;

/**
 * TAGS
 */
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default, Reflect)]
#[reflect(Component)]
pub(super) struct Bullet;

/**
 * ACCUMULATION
 */
#[derive(Component, Reflect)]
#[reflect(Component)]
pub(super) struct ComponentAccumulator {
    movement: Vec2,
}

impl ComponentAccumulator {
    pub(super) fn get_result(&self) -> Vec2 {
        return self.movement;
    }

    pub(super) fn add_component(&mut self, component: Vec2) {
        self.movement += component;
    }

    pub(super) fn set_to_zero(&mut self) {
        self.movement = Vec2::ZERO;
    }

    pub(super) fn new() -> Self {
        Self {
            movement: Vec2::ZERO,
        }
    }
}

/**
 * MIXING
 */
#[derive(Component, Reflect)]
#[reflect(Component)]
pub(super) struct MovementMixer {
    speed_factor: f32,
}

impl MovementMixer {
    pub(super) fn new(speed_factor: f32) -> Self {
        Self { speed_factor }
    }

    pub(super) fn get_speed_factor(&self) -> f32 {
        self.speed_factor
    }

    pub(super) fn set_speed_factor(&mut self, speed_factor: f32) {
        self.speed_factor = speed_factor;
    }
}

impl default::Default for MovementMixer {
    fn default() -> Self {
        Self { speed_factor: 1.0 }
    }
}

#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct BulletMovementIntent {
    intent: f32,
}

#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct PositionAccumulator {
    composed_position: Vec2,
    original_position: Vec2,
}

impl PositionAccumulator {
    pub fn new(original_position: Vec2) -> Self {
        Self {
            composed_position: Vec2::ZERO,
            original_position,
        }
    }

    pub fn add_position(&mut self, position: Vec2){
        self.composed_position += position;
    }

    pub fn get_position(&self) -> Vec2{
        return self.composed_position;
    }

    pub fn get_original_position(&self) -> Vec2{
        return self.original_position;
    }

    pub fn set_original_position(&mut self, position: Vec2){
        self.original_position = position;
    }

    pub fn reset(&mut self){
        self.composed_position = Vec2::ZERO;
    }
}

impl Default for PositionAccumulator {
    fn default() -> Self {
        Self {
            composed_position: Vec2::ZERO,
            original_position: Vec2::ZERO,
        }
    }
}

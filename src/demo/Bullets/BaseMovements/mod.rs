use bevy::math::Vec2;
use bevy::{prelude::*};

use crate::AppSystems;
use crate::demo::Bullets::BulletSystems;
use crate::demo::Bullets::Time::BulletLifetime;
use crate::demo::Bullets::components::{Bullet, ComponentAccumulator, PositionAccumulator};

pub mod linear_movement;
pub mod harmonic_movement;

pub use linear_movement::*;
pub use harmonic_movement::*;

pub mod orbital_movement;
pub use orbital_movement::*;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (
            basic_movement_system::<LinearMovement>,
            basic_movement_system::<HarmonicMovement>,
            basic_movement_system::<OrbitalMovement>,
            basic_relative_movement_system::<LinearMovement>,
            basic_relative_movement_system::<HarmonicMovement>,
            basic_relative_movement_system::<OrbitalMovement>,
        )
            .in_set(AppSystems::Update) //Todo, this should not be here
            .in_set(BulletSystems::MovementCalculation), //Todo, this should not be here
    );
}


pub trait BulletMovement {

    /// Calculate the delta movement for a given time interval in local space.
    fn calculate_delta_movement(&self, starting_time: f32, delta_time: f32) -> Vec2{
        return self.calculate_position(starting_time + delta_time) - self.calculate_position(starting_time)
    }

    /// Calculate the absolute movement for a given time starting from time 0, in local space.
    fn calculate_position(&self, time: f32) -> Vec2;
}



pub fn basic_movement_system<T: BulletMovement + Component>(
    basic_movement_query:
        Query<(
            &BulletLifetime,
            &T,
            &mut PositionAccumulator),
        With<Bullet>>,
) {
    println!("--Running absolute movement system--");
        println!(
            "  Movement Type: {}, Query Count: {}",
            std::any::type_name::<T>(),
            basic_movement_query.iter().len()
        );
    for (bullet_lifetime, movement_component, mut accumulator) in basic_movement_query {
        accumulator.add_position(
            movement_component.calculate_position(
                bullet_lifetime.get_time()
            )
        );
    }
}

pub fn basic_relative_movement_system<T: BulletMovement + Component>(
    time: Res<Time>,
    basic_movement_query:
        Query<(
            &T,
            &mut ComponentAccumulator),
        With<Bullet>>,
) {
    println!("--Running relative movement system--");
        println!(
            "  Movement Type: {}, Query Count: {}",
            std::any::type_name::<T>(),
            basic_movement_query.iter().len()
        );
    for (movement_component, mut accumulator) in basic_movement_query {
        accumulator.add_component(
            movement_component.calculate_delta_movement(
                time.elapsed_secs(),
                time.delta_secs(),
            )
        );
    }
}

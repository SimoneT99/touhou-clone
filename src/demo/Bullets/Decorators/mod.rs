mod target_decorator;
pub use target_decorator::*;

mod follow_decorator;
pub use follow_decorator::*;


pub use bevy::prelude::*;

use crate::demo::Bullets::BulletSystems;

/// Decorators Sub-plugin for Bullets
/// Handles bullet effects that modify the transform of the bullet based on external factors.
/// E.g., target tracking, following, etc...
pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (
            target_decorator_system,
            follow_movement_system,
        )
            .in_set(crate::AppSystems::Update)
            .in_set(BulletSystems::PostMovementCalculation)
    );
}

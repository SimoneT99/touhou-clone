use bevy::prelude::*;

use crate::AppSystems;
use crate::demo::Bullets::BulletSystems;

mod systems;
use systems::*;

mod components;
pub use components::*;

/// Bridging Sub-plugin for Bullets
/// Handles the bridging of movement from canonical space the parent space.
pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (bridge_absolute_movement, bridge_relative_movement)
            .in_set(AppSystems::Update)
            .in_set(BulletSystems::PostMovementCalculation),
    );
}

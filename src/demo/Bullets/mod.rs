use bevy::{
    app::{App, Startup, Update},
    asset::{AssetServer, Handle},
    ecs::{
        schedule::IntoScheduleConfigs,
        system::{Commands, ResMut},
    },
    image::{Image, ImageLoaderSettings, ImageSampler, TextureAtlasLayout},
    math::{UVec2, ops::sqrt},
};

use bevy::{
    prelude::*
};

use crate::{AppSystems, demo::Bullets::{messages::ProjectileShot}};

mod components;
pub mod messages;
mod resources;
mod systems;
mod Mixer;
mod ParameterFunctions;
mod Time;
mod Bridging;
mod Decorators;

mod BaseMovements;

//NOTE: Eventually these could be red from an INI file
const DEFAULT_BULLETS_SPRITE_PATH: &str = "Bullets/default.png";
const SPRITE_SIZE_X: u32 = 16;
const SPRITE_SIZE_Y: u32 = 16;
const ATLAS_ROWS: u32 = 10;
const ATLAS_COLUMNS: u32 = 8;
const ATLAS_PADDING_X: u32 = 0;
const ATLAS_PADDING_Y: u32 = 0;
const ATLAS_OFFSET_X: u32 = 0;
const ATLAS_OFFSET_Y: u32 = 0;


//TARGET
const TARGET_IMAGE_PATH: &str = "Bullets/target.png";

#[derive(SystemSet, Debug, Clone, Copy, Eq, PartialEq, Hash, PartialOrd, Ord)]
enum BulletSystems {
    /// Tick timers.
    Setup,
    /// Pre Movement calculation.
    PreMovementCalculation,
    ///Movement calculation.
    MovementCalculation,
    /// Post Movement calculation.
    PostMovementCalculation,
}

pub(super) fn plugin(app: &mut App) {

    app.configure_sets(
        Update,
        (
            BulletSystems::Setup,
            BulletSystems::PreMovementCalculation,
            BulletSystems::MovementCalculation,
            BulletSystems::PostMovementCalculation,
        )
            .chain()
    );

    app.add_plugins(Time::plugin);
    app.add_plugins(BaseMovements::plugin);
    app.add_plugins(Bridging::plugin);

    app.add_systems(Startup, default_sprite_loading);
    app.add_systems(Startup, setup_targets);

    app.add_systems(
        Update,
        (
            systems::projectile_shot_system,
            //Mixer::mixing_system,
        )
            .chain()
            .in_set(AppSystems::Update),
    );

    app.add_message::<ProjectileShot>();
}

//Default bullet sprites
fn default_sprite_loading(mut commands: Commands, asset_server: ResMut<AssetServer>) {
    let image_handle: Handle<Image> = asset_server.load_with_settings(
        DEFAULT_BULLETS_SPRITE_PATH,
        |settings: &mut ImageLoaderSettings| {
            // Use `nearest` image sampling to preserve pixel art style.
            settings.sampler = ImageSampler::nearest();
        },
    );

    let tile_size = UVec2::new(SPRITE_SIZE_X, SPRITE_SIZE_Y);
    let padding = Some(UVec2::new(ATLAS_PADDING_X, ATLAS_PADDING_Y));
    let offset = Some(UVec2::new(ATLAS_OFFSET_X, ATLAS_OFFSET_Y));

    let texture_atlas_layout: TextureAtlasLayout =
        TextureAtlasLayout::from_grid(tile_size, ATLAS_COLUMNS, ATLAS_ROWS, padding, offset);

    let atlas_handle: Handle<TextureAtlasLayout> = asset_server.add(texture_atlas_layout);

    commands.insert_resource(resources::DefaultBulletSprites::new(
        image_handle,
        atlas_handle,
        ATLAS_COLUMNS * ATLAS_ROWS,
    ));
}


fn setup_targets(mut commands: Commands, asset_server: ResMut<AssetServer>) {
    let image_handle: Handle<Image> = asset_server.load_with_settings(
        TARGET_IMAGE_PATH,
        |settings: &mut ImageLoaderSettings| {
            // Use `nearest` image sampling to preserve pixel art style.
            settings.sampler = ImageSampler::nearest();
        },
    );

    let target_sprite = Sprite::from_image(image_handle.clone());

    let first_target_entity = commands
        .spawn((
            Transform::from_xyz(0.0, 200.0, 0.0),
            target_sprite.clone(),
        ))
        .id();

    let second_target_entity = commands
        .spawn((
            Transform::from_xyz(100.0, -1.0*((f32::sqrt(3.0)/2.0) * 200.0 - 100.0), 0.0),
            target_sprite.clone(),
        ))
        .id();

    let third_target_entity = commands
        .spawn((
            Transform::from_xyz(-100.0, -1.0*((f32::sqrt(3.0)/2.0) * 200.0 - 100.0), 0.0),
            target_sprite.clone(),
        ))
        .id();

    commands.insert_resource(
        resources::DebugSceneEntities {
        target_for_homing: vec![first_target_entity, second_target_entity, third_target_entity],
    });
}

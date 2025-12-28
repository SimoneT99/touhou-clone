use bevy::{
    app::{App, Startup, Update},
    asset::{AssetServer, Handle},
    ecs::{
        schedule::IntoScheduleConfigs,
        system::{Commands, ResMut},
    },
    image::{Image, ImageLoaderSettings, ImageSampler, TextureAtlasLayout},
    math::UVec2,
};

use bevy::{
    prelude::*
};

use crate::{AppSystems, demo::Bullets::{Movements::FollowMovement, messages::ProjectileShot}};

mod components;
pub mod messages;
mod resources;
mod systems;
mod Movements;
mod Speed;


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


pub(super) fn plugin(app: &mut App) {
    app.add_systems(Startup, default_sprite_loading);
    app.add_systems(Startup, setup_target);


    app.add_systems(
        Update,
        (
            systems::projectile_shot_system,
            Movements::follow_movement_system,
            Movements::linear_movement_system,
            Movements::harmonic_movement_system,
            Movements::aimed_bullet_movement_system,
            Movements::orbital_movement_system,
            systems::mixing_system,
            systems::bridge_movement,
            systems::reset_accumulator,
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


fn setup_target(mut commands: Commands, asset_server: ResMut<AssetServer>) {
    let image_handle: Handle<Image> = asset_server.load_with_settings(
        TARGET_IMAGE_PATH,
        |settings: &mut ImageLoaderSettings| {
            // Use `nearest` image sampling to preserve pixel art style.
            settings.sampler = ImageSampler::nearest();
        },
    );

    let target_entity = commands
        .spawn((
            Transform::from_xyz(0.0, 0.0, 0.0),
            Sprite::from_image(image_handle),
        ))
        .id();

    commands.insert_resource(
        resources::DebugSceneEntities {
        target_for_homing: target_entity,
    });
}

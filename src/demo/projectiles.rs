/* use bevy::image::{ImageLoaderSettings, ImageSampler};
use bevy::{
    prelude::*,
};

use bevy::math::Vec2;
use crate::{AppSystems, PausableSystems};

pub(super) fn plugin(app: &mut App) {

    // Record directional input as movement controls.
    app.add_systems(
        Update,
    move_projectile.in_set(AppSystems::Update).in_set(PausableSystems),
    );
    app.add_systems(
        Update,
    projectile_shot.in_set(AppSystems::Update).in_set(PausableSystems),
    );
    app.add_message::<ProjectileShot>();

}


#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default, Reflect)]
#[reflect(Component)]
struct Bullet;

#[derive(Component, Reflect)]
#[reflect(Component)]
pub(super) struct LinearProjectileMovement {
    direction : Vec2,
    speed : f32
}

impl Default for LinearProjectileMovement{
    fn default() -> Self {
        Self {
            direction: Vec2::ZERO,
            speed: Default::default() }
    }
}

/* const ATLAS_LAYOUT = */

fn projectile(
    direction : Vec2,
    speed : f32,
    position : Vec2,
    texture_atlas_layouts: &mut Assets<TextureAtlasLayout>,
    asset_server: &mut AssetServer,
) -> impl Bundle{

    let atlas_sprite_handle = asset_server.load_with_settings("images/items.png",
        |settings: &mut ImageLoaderSettings| {
            // Use `nearest` image sampling to preserve pixel art style.
            settings.sampler = ImageSampler::nearest();
        },
    );
    let texture_atlas_layout: TextureAtlasLayout = TextureAtlasLayout::from_grid(UVec2::splat(16), 8, 10, Some(UVec2::splat(0)), None);
    let atlas_handle: Handle<TextureAtlasLayout> = texture_atlas_layouts.add(texture_atlas_layout);
    let mut transform = Transform::from_translation(
            position.extend(0.0),
        );
    transform.scale = Vec2::splat(8.0).extend(0.0);

    (
        Bullet,
        Sprite::from_atlas_image(
            atlas_sprite_handle.clone(),
            TextureAtlas {
                layout: atlas_handle,
                index: 77,
            },
        ),
        LinearProjectileMovement{
            direction : direction,
            speed : speed,
        },
        transform,
    )

}

fn move_projectile(
    time: Res<Time>,
    controller_query: Query<(&LinearProjectileMovement, &mut Transform), With<Bullet>>,
) {
    for (linear_movement, mut transform) in controller_query {
        let movement = linear_movement.direction * linear_movement.speed * time.delta_secs();
        transform.translation += movement.extend(0.0);
    }
}

#[derive(Message)]
pub struct ProjectileShot{
    pub facing_direction : Vec2,
    pub position : Vec2,
}

const DEFAULT_SPEED : f32 = 400.0;

fn projectile_shot(
    mut commands: Commands,
    mut texture_atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut asset_server: ResMut<AssetServer>,
    mut projectile_spawn_messages: MessageReader<ProjectileShot>,
) {
    for data in projectile_spawn_messages.read() {
        commands.spawn(
            projectile(
                data.facing_direction,
                DEFAULT_SPEED,
                data.position,
                texture_atlas_layouts.as_mut(),
                asset_server.as_mut()
            ),
        );
    }
}
 */

//! Player-specific behavior.

use bevy::{
    image::{ImageLoaderSettings, ImageSampler}, prelude::*
};
use rand::Rng;

use crate::{
    AppSystems, PausableSystems,
    asset_tracking::LoadResource,
    demo::{
        Bullets::messages::ProjectileShot, animation::PlayerAnimation, movement::{MovementController, ScreenWrap}
    },
};

pub(super) fn plugin(app: &mut App) {
    app.load_resource::<PlayerAssets>();

    // Record directional input as movement controls.
    app.add_systems(
        Update,
        record_player_directional_input
            .in_set(AppSystems::RecordInput)
            .in_set(PausableSystems),
    );
    app.add_systems(
        Update,
        change_weapon
            .in_set(AppSystems::RecordInput)
            .in_set(PausableSystems),
    );
    app.add_systems(
        Update,
        shot_projectile
            .in_set(AppSystems::RecordInput)
            .in_set(PausableSystems),
    );
}

#[derive(Component, Debug, Reflect)]
#[reflect(Component)]
pub struct ShootTimer{
    timer : Timer,
}

#[derive(Component, Debug, Reflect)]
#[reflect(Component)]
pub struct SelectedWeapon(u32);

/// The player character.
pub fn player(
    max_speed: f32,
    player_assets: &PlayerAssets,
    texture_atlas_layouts: &mut Assets<TextureAtlasLayout>,
) -> impl Bundle {
    // A texture atlas is a way to split a single image into a grid of related images.
    // You can learn more in this example: https://github.com/bevyengine/bevy/blob/latest/examples/2d/texture_atlas.rs
    let layout = TextureAtlasLayout::from_grid(UVec2::splat(32), 6, 2, Some(UVec2::splat(1)), None);
    let texture_atlas_layout = texture_atlas_layouts.add(layout);
    let player_animation = PlayerAnimation::new();

    (
        Name::new("Player"),
        Player,
        Sprite::from_atlas_image(
            player_assets.ducky.clone(),
            TextureAtlas {
                layout: texture_atlas_layout,
                index: player_animation.get_atlas_index(),
            },
        ),
        Transform::from_scale(Vec2::splat(4.0).extend(1.0)),
        MovementController {
            max_speed,
            ..default()
        },
        ShootTimer{
            timer : Timer::from_seconds(0.2, TimerMode::Once) //change coodown here
        },
        SelectedWeapon(1),
        ScreenWrap,
        player_animation,
    )
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default, Reflect)]
#[reflect(Component)]
struct Player;

fn record_player_directional_input(
    input: Res<ButtonInput<KeyCode>>,
    mut controller_query: Query<&mut MovementController, With<Player>>,
) {
    // Collect directional input.
    let mut intent = Vec2::ZERO;
    if input.pressed(KeyCode::KeyW) || input.pressed(KeyCode::ArrowUp) {
        intent.y += 1.0;
    }
    if input.pressed(KeyCode::KeyS) || input.pressed(KeyCode::ArrowDown) {
        intent.y -= 1.0;
    }
    if input.pressed(KeyCode::KeyA) || input.pressed(KeyCode::ArrowLeft) {
        intent.x -= 1.0;
    }
    if input.pressed(KeyCode::KeyD) || input.pressed(KeyCode::ArrowRight) {
        intent.x += 1.0;
    }

    // Normalize intent so that diagonal movement is the same speed as horizontal / vertical.
    // This should be omitted if the input comes from an analog stick instead.
    let intent = intent.normalize_or_zero();

    // Apply movement intent to controllers.
    for mut controller in &mut controller_query {
        controller.intent = intent;
    }
}


fn shot_projectile(
    time: Res<Time>,
    input: Res<ButtonInput<KeyCode>>,
    mut projectile_spawn_messages: MessageWriter<ProjectileShot>,
    mut shooting_query: Query<(&Transform, &mut ShootTimer, &SelectedWeapon), With<Player>>,
    windows: Query<&Window>,
    camera_query: Query<(&Camera, &GlobalTransform)>,
) {
    // Get the primary window and mouse position
    let window = if let Some(window) = windows.iter().next() { window } else { return; };
    let Some(cursor_pos) = window.cursor_position() else { return; };

    // Get camera and its transform
    let (camera, camera_transform) = if let Some((cam, trans)) = camera_query.iter().next() {
        (cam, trans)
    } else {
        return;
    };

    // Convert mouse position to world coordinates
    let world_pos = camera.viewport_to_world_2d(camera_transform, cursor_pos) else { return; };

    if world_pos.is_err() {
        return;
    }

    for (transform, mut shoot_timer, selected_weapon) in shooting_query.iter_mut() {
        let position = transform.translation.truncate();

        // Direction from player to mouse
        let forward_direction = (world_pos.unwrap() - position).normalize_or_zero();

        shoot_timer.timer.tick(time.delta());

        if input.pressed(KeyCode::Space) && shoot_timer.timer.finished() {
            shoot_timer.timer.reset();

            projectile_spawn_messages.write(
                ProjectileShot {
                    facing_direction: forward_direction,
                    position,
                    id: selected_weapon.0,
                }
            );
        }
    }
}

fn change_weapon(
    input: Res<ButtonInput<KeyCode>>,
    mut weapon_query: Query<&mut SelectedWeapon, With<Player>>,
){
    for mut weapon in weapon_query {
        if input.pressed(KeyCode::Digit1) {
            weapon.0 = 1;
        }
        if input.pressed(KeyCode::Digit2) {
            weapon.0 = 2;
        }
        if input.pressed(KeyCode::Digit3) {
            weapon.0 = 3;
        }
        if input.pressed(KeyCode::Digit4) {
            weapon.0 = 4;
        }
        if input.pressed(KeyCode::Digit5) {
            weapon.0 = 5;
        }
        if input.pressed(KeyCode::Digit6) {
            weapon.0 = 6;
        }
        if input.pressed(KeyCode::Digit7) {
            weapon.0 = 7;
        }
    }
}

#[derive(Resource, Asset, Clone, Reflect)]
#[reflect(Resource)]
pub struct PlayerAssets {
    #[dependency]
    ducky: Handle<Image>,
    #[dependency]
    pub steps: Vec<Handle<AudioSource>>,
}

impl FromWorld for PlayerAssets {
    fn from_world(world: &mut World) -> Self {
        let assets = world.resource::<AssetServer>();
        Self {
            ducky: assets.load_with_settings(
                "images/ducky.png",
                |settings: &mut ImageLoaderSettings| {
                    // Use `nearest` image sampling to preserve pixel art style.
                    settings.sampler = ImageSampler::nearest();
                },
            ),
            steps: vec![
                assets.load("audio/sound_effects/step1.ogg"),
                assets.load("audio/sound_effects/step2.ogg"),
                assets.load("audio/sound_effects/step3.ogg"),
                assets.load("audio/sound_effects/step4.ogg"),
            ],
        }
    }
}

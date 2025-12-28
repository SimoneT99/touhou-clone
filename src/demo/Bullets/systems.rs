use bevy::prelude::*;

use crate::demo::Bullets::{
    Movements::{AimedBulletMovement, FollowMovement, HarmonicMovement, LinearProjectileMovement, OrbitalMovement}, Speed::{SpeedType, SplineSpeedData, linearly_accelerated::LinearAcceleratedSpeedData}, components::{
        Bullet, ComponentAccumulator, MovementMixer,
    }, messages::ProjectileShot, resources::{DebugSceneEntities, DefaultBulletSprites}
};

pub(super) fn mixing_system(
    mixer_query: Query<(&MovementMixer, &mut ComponentAccumulator), With<Bullet>>,
) {
    for (mixer, mut accumulator) in mixer_query {
        accumulator.scale(Vec2::splat(mixer.get_speed_factor()));
    }
}

/**
 * Bridge systems
 */
pub(super) fn bridge_movement(
    bridge_query: Query<(&ComponentAccumulator, &mut Transform), With<Bullet>>,
) {
    for (accumulator, mut transform) in bridge_query {
        transform.translation += accumulator.get_result().extend(0.0); //we assume 1 to 1 relationship between
    }
}

pub(super) fn reset_accumulator(bridge_query: Query<&mut ComponentAccumulator, With<Bullet>>) {
    for mut accumulator in bridge_query {
        accumulator.reset();
    }
}

/**
 * Projectile spawning
 */
pub(super) fn projectile_shot_system(
    default_sprites: Res<DefaultBulletSprites>,
    default_scene_resources: Res<DebugSceneEntities>,
    mut commands: Commands,
    mut projectile_spawn_messages: MessageReader<ProjectileShot>,
) {
    for data in projectile_spawn_messages.read() {
         match data.id {
            1 => {
                commands.spawn((
                    Bullet,
                    LinearProjectileMovement::new(
                        data.facing_direction,
                        SpeedType::default()
                    ),
                    ComponentAccumulator::new(),
                    MovementMixer::new(10.0),
                    Transform::from_translation(data.position.extend(0.0)).with_scale(Vec2::splat(4.0).extend(0.0)),
                    Sprite::from_atlas_image(
                        default_sprites.get_texture_handle().clone(),
                        TextureAtlas {
                            layout: default_sprites.get_atlas_handle().clone(),
                            index: 77,
                        },
                    ),
                ));
            }
            2 => {
                commands.spawn((
                    Bullet,
                    HarmonicMovement::new(
                        data.facing_direction,
                        10.0,
                        SpeedType::default(),
                        0.0,
                        None
                    ),
                    ComponentAccumulator::new(),
                    MovementMixer::new(10.0),
                    Transform::from_translation(data.position.extend(0.0)).with_scale(Vec2::splat(4.0).extend(0.0)),
                    Sprite::from_atlas_image(
                        default_sprites.get_texture_handle().clone(),
                        TextureAtlas {
                            layout: default_sprites.get_atlas_handle().clone(),
                            index: 78,
                        },
                    ),
                ));
            }
            3 => {
                commands.spawn((
                    Bullet,
                    LinearProjectileMovement::new(data.facing_direction,
                    SpeedType::default()),
                    HarmonicMovement::new(
                        data.facing_direction,
                        10.0,
                        SpeedType::default(),
                        0.0,
                        None
                    ),
                    ComponentAccumulator::new(),
                    MovementMixer::new(10.0),
                    Transform::from_translation(data.position.extend(0.0)).with_scale(Vec2::splat(4.0).extend(0.0)),
                    Sprite::from_atlas_image(
                        default_sprites.get_texture_handle().clone(),
                        TextureAtlas {
                            layout: default_sprites.get_atlas_handle().clone(),
                            index: 79,
                        },
                    ),
                ));
            }
            4 => {
                commands.spawn((
                    Bullet,
                    AimedBulletMovement::new(Some(default_scene_resources.target_for_homing), 40.0),
                    ComponentAccumulator::new(),
                    MovementMixer::new(10.0),
                    Transform::from_translation(data.position.extend(0.0)).with_scale(Vec2::splat(4.0).extend(0.0)),
                    Sprite::from_atlas_image(
                        default_sprites.get_texture_handle().clone(),
                        TextureAtlas {
                            layout: default_sprites.get_atlas_handle().clone(),
                            index: 0,
                        },
                    ),
                ));
            }
            5 => {
                commands.spawn((
                    Bullet,
                    LinearProjectileMovement::new(data.facing_direction,
                    SpeedType::default()
                ),
                    AimedBulletMovement::new(Some(default_scene_resources.target_for_homing), 40.0),
                    ComponentAccumulator::new(),
                    MovementMixer::new(10.0),
                    Transform::from_translation(data.position.extend(0.0)).with_scale(Vec2::splat(4.0).extend(0.0)),
                    Sprite::from_atlas_image(
                        default_sprites.get_texture_handle().clone(),
                        TextureAtlas {
                            layout: default_sprites.get_atlas_handle().clone(),
                            index: 1,
                        },
                    ),
                ));
            }
            6 => {
                commands.spawn((
                    Bullet,
                    FollowMovement::new(
                        Some(default_scene_resources.target_for_homing)
                    ),
                    OrbitalMovement::new(
                        Vec2::ZERO,
                        SpeedType::SPLINE(
                            SplineSpeedData::default()
                        ),
                        data.position,
                    ),
                    ComponentAccumulator::new(),
                    MovementMixer::new(1.0),
                    Transform::from_translation(data.position.extend(0.0)).with_scale(Vec2::splat(4.0).extend(0.0)),
                    Sprite::from_atlas_image(
                        default_sprites.get_texture_handle().clone(),
                        TextureAtlas {
                            layout: default_sprites.get_atlas_handle().clone(),
                            index: 2,
                        },
                    ),
                ));
            }
            7 => {
                commands.spawn((
                    Bullet,
                    FollowMovement::new(
                        Some(default_scene_resources.target_for_homing)
                    ),
                    ComponentAccumulator::new(),
                    MovementMixer::new(1.0),
                    Transform::from_translation(data.position.extend(0.0)).with_scale(Vec2::splat(4.0).extend(0.0)),
                    Sprite::from_atlas_image(
                        default_sprites.get_texture_handle().clone(),
                        TextureAtlas {
                            layout: default_sprites.get_atlas_handle().clone(),
                            index: 3,
                        },
                    ),
                ));
            }
            _ => println!("invalid projectile"),
        };
    }
}

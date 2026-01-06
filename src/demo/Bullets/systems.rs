use std::f32::consts::{E, PI};

use bevy::{asset::ron::value::F32, math::Affine2, prelude::*};

use crate::demo::Bullets::{
    BaseMovements::{HarmonicMovement, LinearMovement}, Bridging::{self, BridgingData}, ParameterFunctions::{ParameterFunction}, Time::BulletLifetime, components::{Bullet, ComponentAccumulator, PositionAccumulator}, messages::ProjectileShot, resources::{DebugSceneEntities, DefaultBulletSprites}
};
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
        print!(
            "Spawning projectile of type {} at position {:?}\n",
            data.id,
            data.position
        );
         match data.id {
            1 => {
                commands.spawn((
                    Bullet,
                    BulletLifetime::default(),
                    HarmonicMovement::new(
                        data.facing_direction,
                        ParameterFunction::from_constant(200.0),
                        ParameterFunction::from_constant(0.5* PI),
                        ParameterFunction::from_constant(0.0),
                    ),
                    PositionAccumulator::new(data.position),
                    BridgingData::new(true, false, Affine2::IDENTITY),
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


/* 2 => {
    commands.spawn((
        Bullet,
        HarmonicMovement::new(
            data.facing_direction,
            StatefulFunction::from_constant(100.0),
            StatefulFunction::from_linear(
                0.0, 0.0, 10.0, 2.0
            ),
            StatefulFunction::from_constant(0.0)
        ),
        MovementMixerData::default(),
        ComponentAccumulator::new(),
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
        StatefulFunction::default()),
        MovementMixerData::default(),
        ComponentAccumulator::new(),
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
        HomingMovement::new(
        Some(
            default_scene_resources.target_for_homing
        ),
        StatefulFunction::from_linear_spline(
            vec![(0.0, 0.0), (1.0, 200.0)],
        )),
        ComponentAccumulator::new(),
        MovementMixerData::default(),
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
        StatefulFunction::default()
    ),
        HomingMovement::new(Some(default_scene_resources.target_for_homing),
        StatefulFunction::from_linear_spline(
            vec![(0.0, 0.0), (4.0, 50.0)],
        )),
        ComponentAccumulator::new(),
        MovementMixerData::default(),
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

    let orbital_movement = OrbitalMovement::from_radius_direction(
            data.position - Vec2::ZERO,
            StatefulFunction::SPLINE(
                SplineFunctionData::default()
            ),
            StatefulFunction::from_linear_spline(
                vec![(0.0, 0.0), (2.0, 400.0), (4.0, 100.0)],
            ),
        );

    let starting_position = orbital_movement.calculate_relative_position(Vec2::ZERO);

    commands.spawn((
        Bullet,
        orbital_movement,
        ComponentAccumulator::new(),
        Transform::from_translation(starting_position.extend(0.0)).with_scale(Vec2::splat(4.0).extend(0.0)),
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
        MovementMixerData::default(),
        Transform::from_translation(data.position.extend(0.0)).with_scale(Vec2::splat(4.0).extend(0.0)),
        Sprite::from_atlas_image(
            default_sprites.get_texture_handle().clone(),
            TextureAtlas {
                layout: default_sprites.get_atlas_handle().clone(),
                index: 3,
            },
        ),
    ));
} */

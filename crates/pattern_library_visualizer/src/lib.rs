use core::panic;
use std::{collections::HashMap};
use bevy::{diagnostic::FrameTimeDiagnosticsPlugin, image::{ImageLoaderSettings, ImageSampler}, prelude::*, render::settings};

mod pattern;


use parameter_function::ParameterFunctions::{BaseFunctions::{BaseFunction, PolinomialFunction}, CompositeFunctions::ClampedFunctionData, ParameterFunction};
use pattern::*;

mod visualizer;
use pattern_library::prelude::*;
use visualizer::*;

const PATTERN : &str = "Lemniscate"; // Options: "Circular", "Ellipsal", "Lemniscate", "Rose"

#[derive(Resource, Reflect)]
struct StartupSettings{
    pattern: Option<String>,
}

pub fn start(pattern: Option<String>) -> () {

    let mut app = App::new();
    app.insert_resource(StartupSettings{
        pattern,
    });

    app
        .add_plugins(visualizer::plugin)
        .add_plugins(DefaultPlugins)
        .add_plugins(FrameTimeDiagnosticsPlugin::default())
        .add_systems(Startup, setup)
        .add_systems(Startup, (add_dot_settings, spawn_dot).chain())
        .add_systems(Update, draw_gizmos)
        .add_systems(Update, update_dot_sprite)
        .add_systems(Update, visualize_pattern_system)
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn((Name::new("Camera"), Camera2d));
    commands.insert_resource(AnimationTime { time: 0.0 });
}

#[derive(Resource, Clone, Reflect)]
#[reflect(Resource)]
pub struct AnimationTime {
    time: f32,
}

pub fn draw_gizmos(settings: Res<VisualizerSettings>, mut gizmos: Gizmos, time: Res<Time>) {
    if !settings.get_draw_gizmos() {
        return;
    }
    let (large_cell_number, large_cell_size) = settings.get_large_cells();
    let (small_cell_number, small_cell_size) = settings.get_small_cell();

    gizmos.grid_2d(
        Isometry2d::IDENTITY,
        UVec2::new(small_cell_number, small_cell_number),
        Vec2::new(small_cell_size, small_cell_size),
        // Dark gray
        LinearRgba::gray(0.05).with_alpha(0.2),
    );
    gizmos.grid_2d(
        Isometry2d::IDENTITY,
        UVec2::new(large_cell_number, large_cell_number),
        Vec2::new(large_cell_size, large_cell_size),
        // Dark gray
        LinearRgba::gray(0.05),
    );

    let half_axys = (large_cell_size * large_cell_number as f32) / 2.0;
    gizmos.line_2d(
        Vec2::new(-half_axys, 0.0),
        Vec2::new(half_axys, 0.0),
        LinearRgba::gray(0.1),
    );
    gizmos.line_2d(
        Vec2::new(0.0, -half_axys),
        Vec2::new(0.0, half_axys),
        LinearRgba::gray(0.1),
    );
}

#[derive(Component, Reflect, Debug, Default)]
#[reflect(Component)]
struct Dot;

fn spawn_dot(mut commands: Commands, dot_settings: Res<DotSettings>) -> () {
    commands.spawn((
        Name::new("Dot"),
        Sprite::from_image(
            dot_settings
                .avaiable_sprites
                .get(&(dot_settings.selected_sprite as u16))
                .unwrap()
                .clone(),
        ),
        Transform::default().with_translation(Vec3::new(0.0, 0.0, 10.0)),
        PatternComponent::new(
            get_pattern(
                match dot_settings.pattern.as_str() {
                    "" => "Circular",
                    other => other,
                }),
        ),
        Dot,
    ));
}


fn get_pattern(pattern: &str) -> PatternsCartesian {

    let parameters = PatternParameters::new(
                        ParameterFunction::from_constant(3.0),
                        ParameterFunction::from_constant(
                            std::f32::consts::PI*0.5),
                        ParameterFunction::from_constant(1.0)
                    );

    let clamped_linear = ParameterFunction::CLAMPED_FUNCTION(
        ClampedFunctionData::new(
            ParameterFunction::BASE_FUNCTION(
                BaseFunction::Polinomial(
                    PolinomialFunction::new(1).unwrap(),
                )
            ),
            0.0,
            8.0,
        ).unwrap()
    );

    match pattern {
        "Circular" => {
            return PatternsCartesian::Circular(
                CircularPattern::new(
                    parameters,
                )
            );
        },
        "Ellipsal" => {
            return PatternsCartesian::Ellipsal(
                EllipsalPattern::new(
                    ParameterFunction::from_constant(100.0),
                    ParameterFunction::from_constant(50.0),
                    parameters,
                )
            );
        },
        "Lemniscate" => {
            return PatternsCartesian::LemniscateBernulli(
                LemniscateBernulliPattern::new(
                    ParameterFunction::from_constant(2.0),
                        parameters,
                    ),
                );
        },
        "Rose" => {
            return PatternsCartesian::Rose(
                            RosePattern::new(
                                ParameterFunction::from_constant(
                                    3.5
                                ),
                                parameters,
                                ),
                            );
                    },
        _ => {panic!("Pattern not recognized: {}", pattern);}
    }
}


#[derive(Resource, Reflect)]
#[reflect(Resource)]
struct DotSettings {
    pattern: String, // heap based string
    selected_sprite: usize,
    avaiable_sprites: HashMap<u16, Handle<Image>>,
    sprite_size: u32,
}

impl DotSettings {
    fn new(asset_server: &mut AssetServer, pattern: Option<String>) -> Self {

        let mut map = HashMap::<u16, Handle<Image>>::new();

        // Dot sprite

        let handle: Handle<Image> = asset_server.load_with_settings(
                "DotSprites/TestDot32_32.png",
                |settings: &mut ImageLoaderSettings| {
                    // Use `nearest` image sampling to preserve pixel art style.
                    settings.sampler = ImageSampler::nearest();
                },
            );

        map.insert(1, handle);

        // Star sprite

        let handle: Handle<Image> = asset_server.load_with_settings(
                "DotSprites/TestStar31_31.png",
                |settings: &mut ImageLoaderSettings| {
                    // Use `nearest` image sampling to preserve pixel art style.
                    settings.sampler = ImageSampler::nearest();
                },
            );

        map.insert(2, handle);

        // Coordinates sprite

        let handle: Handle<Image> = asset_server.load_with_settings(
                "DotSprites/Coordinates31_31.png",
                |settings: &mut ImageLoaderSettings| {
                    // Use `nearest` image sampling to preserve pixel art style.
                    settings.sampler = ImageSampler::nearest();
                },
            );

        map.insert(3, handle);

        Self {
            selected_sprite: 2,
            avaiable_sprites: map,
            sprite_size: 32,
            pattern: match pattern {
                Some(p) => p,
                None => "Circular".to_string(),
        }
        }
    }
}

fn add_dot_settings(mut commands: Commands, mut asset_server: ResMut<AssetServer>, startupSettings: Res<StartupSettings>) {
    commands.insert_resource(DotSettings::new(asset_server.as_mut(), startupSettings.pattern.clone()));
}

fn update_dot_sprite(
    dot_settings: Res<DotSettings>,
    mut query: Query<&mut Sprite, With<Dot>>,
) {
    if !dot_settings.is_changed() {
        return;
    }
    for mut sprite in query.iter_mut() {
        if let Some(handle) = dot_settings
            .avaiable_sprites
            .get(&(dot_settings.selected_sprite as u16))
        {
            sprite.image = handle.clone();
            sprite.custom_size = Some(Vec2::splat(dot_settings.sprite_size as f32));
        }
    }
}

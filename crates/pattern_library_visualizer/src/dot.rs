
#[derive(Resource, Reflect)]
#[reflect(Resource)]
struct DotSettings {
    selected_sprite: usize,
    avaiable_sprites: HashMap<u16, Handle<Image>>,
    sprite_size: u32,
}

impl DotSettings {
    fn new(asset_server: &mut AssetServer) -> Self {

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
        }
    }
}

fn add_dot_settings(mut commands: Commands, mut asset_server: ResMut<AssetServer>) {
    commands.insert_resource(DotSettings::new(asset_server.as_mut()));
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

use bevy::reflect::Reflect;
use bevy::prelude::*;

#[derive(Resource, Clone, Reflect)]
#[reflect(Resource)]
pub(super) struct DefaultBulletSprites{
    texture_handle : Handle<Image>,
    atlas_handle :  Handle<TextureAtlasLayout>,
    max_sprites : u32,
}

impl DefaultBulletSprites{
    pub fn get_texture_handle(&self) -> &Handle<Image>{
        &self.texture_handle
    }

    pub fn get_atlas_handle(&self) -> &Handle<TextureAtlasLayout>{
        &self.atlas_handle
    }

    pub fn new(texture_handle : Handle<Image>, atlas_handle :  Handle<TextureAtlasLayout>, max_sprites : u32) -> Self{
        Self{
            texture_handle,
            atlas_handle,
            max_sprites
        }
    }
}


#[derive(Resource, Clone, Reflect)]
#[reflect(Resource)]
pub(super) struct DebugSceneEntities{
    pub target_for_homing : Vec<Entity>,
}

use bevy::{
    prelude::*
};

#[derive(Message)]
pub struct ProjectileShot{
    pub id : u32,
    pub facing_direction : Vec2,
    pub position : Vec2,
}

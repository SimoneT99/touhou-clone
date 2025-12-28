use bevy::{prelude::*, render::alpha};

use crate::demo::Bullets::{
    Speed::SpeedType, components::{Bullet, ComponentAccumulator}
};

#[derive(Component)]
pub struct OrbitalMovement {
    // Parameters
    angular_speed: SpeedType, // Radians per second, positive is counter-clockwise
    radius: f32,

    // Support data
    latest_angle: Option<f32>,
}


impl OrbitalMovement {

    pub fn new(center: Vec2, angular_speed: SpeedType, starting_position: Vec2) -> Self {
        let radius = f32::abs((starting_position - center).length());
        let alpha = f32::atan2(starting_position.y - center.y, starting_position.x - center.x);

        Self {

            angular_speed,
            radius,

            latest_angle: Some(alpha),
        }
    }

    pub fn calculate_delta_movement(&mut self, delta_time: f32) -> Vec2 {

        let alpha_x = self.latest_angle.unwrap_or(0.0) + self.angular_speed.calculate_speed(delta_time)* delta_time;
        let alpha_y = self.latest_angle.unwrap_or(0.0);

        let sin_plus_component = f32::sin((alpha_x + alpha_y)/2.0); //here a bitshift + magic number could be used
        let sin_minus_component = f32::sin((alpha_x - alpha_y)/2.0);
        let cos_plus_component = f32::cos((alpha_x + alpha_y)/2.0);

        let x = -2.0 * self.radius * sin_plus_component * sin_minus_component;
        let y = 2.0 * self.radius * sin_minus_component * cos_plus_component;

        self.latest_angle = Some(alpha_x);

        return Vec2::new(x, y);
    }

}

pub fn orbital_movement_system(
    time: Res<Time>,
    controller_query: Query<(&mut OrbitalMovement, &mut ComponentAccumulator), With<Bullet>>,
) {
    for (mut orbital_movement, mut accumulator) in controller_query {
        accumulator.add_component(orbital_movement.calculate_delta_movement(time.delta_secs()));
    }
}

use crate::demo::Bullets::Speed::{constant_speed::ConstantSpeedData, linearly_accelerated::LinearAcceleratedSpeedData, speed_handler::SpeedCalculation};

pub mod linearly_accelerated;
pub mod speed_handler;
pub mod constant_speed;
pub mod spline_speed;

pub use linearly_accelerated::*;
pub use constant_speed::*;
pub use speed_handler::*;
pub use spline_speed::*;

pub enum SpeedType {
    CONSTANT(ConstantSpeedData),
    LINEAR(LinearAcceleratedSpeedData),
    SPLINE(SplineSpeedData),
}

impl SpeedType {
    pub fn calculate_speed(&mut self, delta_time: f32) -> f32 {
        match self {
            SpeedType::CONSTANT(data) => {
                data.update(delta_time);
                data.get_speed()
            },
            SpeedType::LINEAR(data) => {
                data.update(delta_time);
                data.get_speed()
            },
            SpeedType::SPLINE(data) => {
                data.update(delta_time);
                data.get_speed()
            },
        }
    }
}

impl Default for SpeedType {
    fn default() -> Self {
        SpeedType::CONSTANT(ConstantSpeedData::new(40.0))
    }
}

use crate::demo::Bullets::Speed::speed_handler::SpeedCalculation;

pub struct ConstantSpeedData {
    speed: f32,
}

impl ConstantSpeedData {
    pub fn new(speed: f32) -> Self {
        Self { speed }
    }
}

impl Default for ConstantSpeedData {
    fn default() -> Self {
        Self { speed: 40.0 }
    }
}

impl SpeedCalculation for ConstantSpeedData {
    fn get_speed(&self) -> f32 {
        return self.speed;
    }

    fn update(&mut self, _delta_time: f32) -> () {
        //Constant speed does not need to be updated
    }

    fn reset(&mut self) -> () {
        //Constant speed does not need to be reset
    }
}

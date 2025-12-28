use crate::demo::Bullets::Speed::speed_handler::SpeedCalculation;

pub struct LinearAcceleratedSpeedData {
    starting_speed: f32,
    acceleration: f32,
    max_speed: f32,

    //elapsed time since the acceleration started
    elapsed: Option<f32>,
}

impl LinearAcceleratedSpeedData {
    pub fn new(starting_speed: f32, acceleration: f32, max_speed: f32) -> Self {
        Self {
            starting_speed,
            acceleration,
            max_speed,
            elapsed: Some(0.0),
        }
    }
}

impl Default for LinearAcceleratedSpeedData {
    fn default() -> Self {
        Self {
            starting_speed: 20.0,
            acceleration: 10.0,
            max_speed: 100.0,
            elapsed: Some(0.0),
        }
    }
}

impl SpeedCalculation for LinearAcceleratedSpeedData {
    fn get_speed(&self) -> f32 {
        return f32::min(
            self.starting_speed + self.acceleration * self.elapsed.unwrap_or(0.0),
            self.max_speed,
        );
    }

    fn update(&mut self, delta_time: f32) -> () {
        if self.elapsed.is_none() {
            self.elapsed = Some(0.0);
        }
        self.elapsed = Some(self.elapsed.unwrap() + delta_time);
    }

    fn reset(&mut self) -> () {
        self.elapsed = Some(0.0);
    }
}

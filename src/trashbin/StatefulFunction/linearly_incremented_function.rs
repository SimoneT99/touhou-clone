use bevy::reflect::Reflect;

use crate::demo::Bullets::StatefulFunction::StatefulFunctionCalculation;

#[derive(Reflect)]
pub struct LinearlyIncrementedFunctionData {
    starting_speed: f32,
    acceleration: f32,

    upper_limit: f32,
    lower_limit: f32,

    //elapsed time since the acceleration started
    elapsed: f32,
}

impl LinearlyIncrementedFunctionData {
    pub fn new(starting_speed: f32, acceleration: f32, upper_limit: f32, lower_limit: f32) -> Self {
        Self {
            starting_speed,
            acceleration,
            upper_limit,
            lower_limit,
            elapsed: 0.0,
        }
    }
}

impl Default for LinearlyIncrementedFunctionData {
    fn default() -> Self {
        Self {
            starting_speed: 20.0,
            acceleration: 10.0,
            upper_limit: 100.0,
            lower_limit: 0.0,
            elapsed: 0.0,
        }
    }
}

impl StatefulFunctionCalculation for LinearlyIncrementedFunctionData {
    fn get_current(&self) -> f32 {
        return self.get_absolute(self.elapsed);
    }

    fn get_absolute(&self, x: f32) -> f32 {
        return f32::clamp(
            self.starting_speed + self.acceleration * x,
            self.lower_limit,
            self.upper_limit,
        );
    }

    fn update(&mut self, delta_time: f32) -> () {
        self.elapsed += delta_time;
    }

    fn reset(&mut self) -> () {
        self.elapsed = 0.0;
    }
}

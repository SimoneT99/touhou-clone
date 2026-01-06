use bevy::reflect::Reflect;
use crate::demo::Bullets::StatefulFunction::StatefulFunctionCalculation;

#[derive(Reflect)]
pub struct ConstantFunction {
    speed: f32,
}

impl ConstantFunction {
    pub fn new(speed: f32) -> Self {
        Self { speed }
    }
}

impl Default for ConstantFunction {
    fn default() -> Self {
        Self { speed: 40.0 }
    }
}

impl StatefulFunctionCalculation for ConstantFunction {
    fn get_current(&self) -> f32 {
        return self.speed;
    }

    fn get_absolute(&self, _x: f32) -> f32 {
        return self.speed;
    }

    fn update(&mut self, _delta_time: f32) -> () {
        //Constant speed does not need to be updated
    }

    fn reset(&mut self) -> () {
        //Constant speed does not need to be reset
    }
}

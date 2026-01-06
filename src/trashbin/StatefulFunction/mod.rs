use crate::demo::Bullets::StatefulFunction::constant_function::ConstantFunction;

mod constant_function;
mod linearly_incremented_function;
mod spline_function;

use bevy::reflect::Reflect;
use linearly_incremented_function::*;
use spline_function::*;
use splines::Spline;

#[derive(Reflect)]
pub enum StatefulFunction {
    CONSTANT(ConstantFunction),
    LINEAR(LinearlyIncrementedFunctionData),
    SPLINE(SplineFunctionData),
}

pub trait StatefulFunctionCalculation {
    fn get_absolute(&self, x: f32) -> f32;
    fn get_current(&self) -> f32;
    fn update(&mut self, delta_x: f32) -> ();
    fn update_and_get(&mut self, delta_x: f32) -> f32 {
        self.update(delta_x);
        self.get_current()
    }
    fn reset(&mut self) -> ();
}


impl StatefulFunction {

    pub fn from_constant(speed: f32) -> Self {
        return StatefulFunction::CONSTANT(ConstantFunction::new(speed));
    }

    pub fn from_linear(
        starting_speed: f32,
        min_speed: f32,
        max_speed: f32,
        acceleration: f32) -> Self {
        return StatefulFunction::LINEAR(LinearlyIncrementedFunctionData::new(
            starting_speed,
            acceleration,
            max_speed,
            min_speed));
    }

    pub fn from_linear_spline(spline: Vec<(f32, f32)>) -> Self {
        let spline = Spline::from_vec(
            spline
                .into_iter()
                .map(|(t, v)| splines::Key::new(t, v, splines::Interpolation::Linear))
                .collect(),
        );
        return StatefulFunction::SPLINE(SplineFunctionData::new(spline));
    }

}

impl Default for StatefulFunction {
    fn default() -> Self {
        StatefulFunction::CONSTANT(ConstantFunction::new(40.0))
    }
}

impl StatefulFunctionCalculation for StatefulFunction{

    fn get_absolute(&self, x: f32) -> f32 {
        match self {
            StatefulFunction::CONSTANT(data) => data.get_absolute(x),
            StatefulFunction::LINEAR(data) => data.get_absolute(x),
            StatefulFunction::SPLINE(data) => data.get_absolute(x),
        }
    }

    fn get_current(&self) -> f32 {
        match self {
            StatefulFunction::CONSTANT(data) => data.get_current(),
            StatefulFunction::LINEAR(data) => data.get_current(),
            StatefulFunction::SPLINE(data) => data.get_current(),
        }
    }

    fn update(&mut self, delta_x: f32) -> () {
        match self {
            StatefulFunction::CONSTANT(data) => data.update(delta_x),
            StatefulFunction::LINEAR(data) => data.update(delta_x),
            StatefulFunction::SPLINE(data) => data.update(delta_x),
        }
    }

    fn reset(&mut self) -> () {
        match self {
            StatefulFunction::CONSTANT(data) => data.reset(),
            StatefulFunction::LINEAR(data) => data.reset(),
            StatefulFunction::SPLINE(data) => data.reset(),
        }
    }

}

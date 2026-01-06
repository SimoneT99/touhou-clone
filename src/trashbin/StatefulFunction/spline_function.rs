use std::f32::consts::PI;

use bevy::reflect::Reflect;
use splines::{Interpolation, Key, Spline};
use crate::demo::Bullets::StatefulFunction::StatefulFunctionCalculation;

/// Wrapper over library data
#[derive(Reflect)]
pub struct SplineFunctionData {
    #[reflect(ignore)]
    spline : Spline<f32, f32>,

    //support
    elapsed_time : Option<f32>,
}


impl SplineFunctionData {
    pub fn new(spline: Spline<f32, f32>) -> Self {
        Self { spline, elapsed_time: Some(0.0) }
    }
}

impl Default for SplineFunctionData {
    fn default() -> Self {
        let keys = vec![
            Key::new(0.0, 2.0 * PI, Interpolation::Linear),
            Key::new(2.0, 2.0 * PI, Interpolation::Linear),
            Key::new(6.0, 0.0 * PI, Interpolation::Linear),
        ];
        let spline = Spline::from_vec(keys);
        Self { spline, elapsed_time: Some(0.0) }
    }
}

impl StatefulFunctionCalculation for SplineFunctionData {

    fn get_current(&self) -> f32 {
        let time = self.elapsed_time.unwrap_or(0.0);
        match self.spline.clamped_sample(time) {
            Some(speed) => speed,
            None => 0.0,
        }
    }

    fn get_absolute(&self, x: f32) -> f32 {
        match self.spline.clamped_sample(x) {
            Some(speed) => speed,
            None => 0.0,
        }
    }

    fn update(&mut self, delta_time: f32) -> () {
        if self.elapsed_time.is_none() {
            self.elapsed_time = Some(0.0);
        }
        self.elapsed_time = Some(self.elapsed_time.unwrap() + delta_time);
    }

    fn reset(&mut self) -> () {
        self.elapsed_time = Some(0.0);
    }
}

use std::f32::consts::PI;

use splines::{Interpolation, Key, Spline};

use crate::demo::Bullets::Speed::speed_handler::SpeedCalculation;

pub struct SplineSpeedData {
    spline : Spline<f32, f32>,

    //support
    elapsed_time : Option<f32>,
}

impl SplineSpeedData {
    pub fn new(spline: Spline<f32, f32>) -> Self {
        Self { spline, elapsed_time: Some(0.0) }
    }
}

impl Default for SplineSpeedData {
    fn default() -> Self {
        let keys = vec![
            Key::new(0.0, 2.0 * PI, Interpolation::Linear),
            Key::new(2.0, 2.0 * PI, Interpolation::Linear),
            Key::new(6.0, 0.0, Interpolation::Linear),
        ];
        let spline = Spline::from_vec(keys);
        Self { spline, elapsed_time: Some(0.0) }
    }
}

impl SpeedCalculation for SplineSpeedData {

    fn get_speed(&self) -> f32 {
        let time = self.elapsed_time.unwrap_or(0.0);
        match self.spline.clamped_sample(time) {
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

use bevy_math::Vec2;
use parameter_function::ParameterFunctions::{ParameterFunction, ParameterFunctionCalculation};
use crate::pattern_library::{BidimensionalPattern, PatternParameters};

pub struct LemniscateBernulliPattern{
    a: ParameterFunction<f32>,
    parameters : PatternParameters,
}

impl LemniscateBernulliPattern{
    pub fn new(a: ParameterFunction<f32>, parameters: PatternParameters) -> Self{
        LemniscateBernulliPattern{
            a,
            parameters
        }
    }

    pub(super) fn get_a(&self) -> &ParameterFunction<f32> {
        return &self.a;
    }

    pub(super) fn set_a(&mut self, a: ParameterFunction<f32>) {
        self.a = a;
    }
}

impl BidimensionalPattern for LemniscateBernulliPattern{
    fn get_polar_coordinates(&self, time: f32) -> Vec2 {
        let vector = self.get_vector(time);
        let r = (vector.x * vector.x + vector.y * vector.y).sqrt();
        let angle = vector.y.atan2(vector.x);

        return Vec2::new(r, angle);
    }

    fn get_vector(&self, time: f32) -> Vec2 {
        let a = self.a.get_value(time).unwrap_or(0.0);
        let t = self.parameters.frequency().get_integral(time).unwrap_or(0.0) + self.parameters.phase().get_value(time).unwrap_or(0.0);

        let sin_t = t.sin();
        let cos_t = t.cos();
        let denom = 1.0 + sin_t * sin_t;

        let x = a * cos_t / denom;
        let y = a * sin_t * cos_t / denom;

        // Converti in polari
        return Vec2::new(x, y);
    }

    fn get_parameters(&self) -> &PatternParameters {
        &self.parameters
    }

    fn get_mut_parameters(&mut self) -> &mut PatternParameters {
        &mut self.parameters
    }
}

use bevy::reflect::Reflect;

use crate::demo::Bullets::ParameterFunctions::{ParameterFunction, ParameterFunctionCalculation};

// --- Functions ---
#[derive(Reflect)]
pub enum TrigonometricFunction {
    Sine,
    Cosine,
    Tangent,
    ArcSine,
    ArcCosine,
    ArcTangent,
}

impl ParameterFunctionCalculation for TrigonometricFunction {

    fn get_value(&self, x: f32) -> f32 {
        let trig_value = match self {
            TrigonometricFunction::Sine => x.sin(),
            TrigonometricFunction::Cosine => x.cos(),
            TrigonometricFunction::Tangent =>  x.tan(), // Note: tangent is undefined for odd multiples of π/2, todo handle this case properly
            TrigonometricFunction::ArcSine => {if x >= -1.0 && x <= 1.0 {x.asin()} else {f32::NAN}},
            TrigonometricFunction::ArcCosine => {if x >= -1.0 && x <= 1.0 {x.acos()} else {f32::NAN}},
            TrigonometricFunction::ArcTangent => x.atan(),
        };
        return trig_value;
    }

    fn get_integral(&self, x: f32) -> f32 {
        let integral_value = match self {
            TrigonometricFunction::Sine => -x.cos(),
            TrigonometricFunction::Cosine => x.sin(),
            TrigonometricFunction::Tangent => - x.ln().cos().abs(),
            TrigonometricFunction::ArcSine => x * x.asin() + (1.0 - x * x).sqrt(),
            TrigonometricFunction::ArcCosine => - x * x.acos() + (1.0 - x * x).sqrt(),
            TrigonometricFunction::ArcTangent => x * x.atan() - 0.5 * (1.0 + x * x).ln(),
        };
        return integral_value;
    }
}

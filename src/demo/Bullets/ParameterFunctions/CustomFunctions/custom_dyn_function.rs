use bevy::reflect::Reflect;
use crate::demo::Bullets::ParameterFunctions::{ConstantFunction, ParameterFunctionCalculation};
use bevy::prelude::ReflectDefault;

#[derive(Reflect)]
#[reflect(Default)]
pub struct CustomDynFunctionData{

    /// The function to be used for calculations
    /// It needs to be a boxed trait object implementing ParameterFunctionCalculation
    /// Also, it needs to be Send + Sync to be used in Bevy's ECS
    #[reflect(ignore)]
    function : Box<dyn ParameterFunctionCalculation + Send + Sync>,
}

impl CustomDynFunctionData {
    pub fn new(function: Box<dyn ParameterFunctionCalculation + Send + Sync>) -> Self {
        Self {
            function,
        }
    }
}

impl Default for CustomDynFunctionData {
    fn default() -> Self {
        let default_function =
            Box::new(ConstantFunction::default());
        Self {
            function: default_function,
        }
    }
}


impl ParameterFunctionCalculation for CustomDynFunctionData {

    fn get_value(&self, x: f32) -> f32 {
        return self.function.get_value(x)
    }

    fn get_integral(&self, x: f32) -> f32 {
        return self.function.get_integral(x)
    }
}

// mod definition
mod ParameterFunctions;


// mod exposition
pub mod prelude {
    pub use crate::ParameterFunctions::builder::{ParameterFunctionBuilder, StandardParameterFunctionBuilder};
    pub use crate::ParameterFunctions::BaseFunctions::{
        BaseFunction,
        BaseFunctionParameters,
        ParametricFunction,
        ExponentialFunction,
        ConstantFunction,
        PolinomialFunction,
        TrigonometricFunction,
        LogarithmicFunction,
        LogisticFunction,
    };
    pub use crate::ParameterFunctions::CompositeFunctions::ClampedFunctionData;
    pub use crate::ParameterFunctions::{
        ParameterFunction,
        ParameterFunctionCalculation,
    };
    pub use crate::ParameterFunctions::error_handling::{
        ParameterFunctionValueError,
        ParameterFunctionIntegralError,
    };
}

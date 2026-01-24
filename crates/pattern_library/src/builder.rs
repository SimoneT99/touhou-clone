use crate::pattern_library::{BidimensionalPattern, PatternsCartesian};
use parameter_function::ParameterFunctions::ParameterFunction;

pub trait PatternBuilder {
    fn set_base_pattern(&mut self, pattern: PatternsCartesian) -> &mut Self;
    fn with_frequency_function(&mut self, frequency: ParameterFunction<f32>) -> &mut Self;
    fn with_amplitude_function(&mut self, amplitude: ParameterFunction<f32>) -> &mut Self;
    fn with_phase_function(&mut self, phase: ParameterFunction<f32>) -> &mut Self;

    fn get_pattern(self) -> Option<PatternsCartesian>;
}

#[derive(Default)]
pub struct StandardPatternBuilder {
    base_pattern: Option<PatternsCartesian>,
    frequency_function: Option<ParameterFunction<f32>>,
    amplitude_function: Option<ParameterFunction<f32>>,
    phase_function: Option<ParameterFunction<f32>>,
}

impl StandardPatternBuilder {
    pub fn new() -> Self {
        StandardPatternBuilder {
            base_pattern: None,
            frequency_function: None,
            amplitude_function: None,
            phase_function: None,
        }
    }
}

impl PatternBuilder for StandardPatternBuilder {
    fn set_base_pattern(&mut self, pattern: PatternsCartesian) -> &mut Self {
        self.base_pattern = Some(pattern);
        self
    }

    fn with_frequency_function(&mut self, frequency: ParameterFunction<f32>) -> &mut Self {
        self.frequency_function = Some(frequency);
        self
    }

    fn with_amplitude_function(&mut self, amplitude: ParameterFunction<f32>) -> &mut Self {
        self.amplitude_function = Some(amplitude);
        self
    }

    fn with_phase_function(&mut self, phase: ParameterFunction<f32>) -> &mut Self {
        self.phase_function = Some(phase);
        self
    }

    fn get_pattern(self) -> Option<PatternsCartesian> {
        let mut base_pattern = self.base_pattern?;
        let mut parameters = base_pattern.get_mut_parameters();

        // Applica le modifiche se presenti
        if let Some(freq) = self.frequency_function {
            parameters.set_frequency(freq);
        }
        if let Some(amp) = self.amplitude_function {
            parameters.set_amplitude(amp);
        }
        if let Some(phase) = self.phase_function {
            parameters.set_phase(phase);
        }

        Some(base_pattern)
    }
}

use bevy::prelude::*;
use pattern_library::prelude::*;

use crate::{Dot, visualizer::VisualizerSettings};

#[derive(Component)]
pub struct PatternComponent {
    pattern: PatternsCartesian,
}

impl PatternComponent {
    pub fn new(pattern: PatternsCartesian) -> Self {
        Self { pattern }
    }

    pub fn get_pattern(&self) -> &PatternsCartesian {
        &self.pattern
    }
}

impl Default for PatternComponent {
    fn default() -> Self {
        Self {
            pattern: PatternsCartesian::default(),
        }
    }
}

pub fn visualize_pattern_system(
    time: Res<Time>,
    visualizer_settings: Res<VisualizerSettings>,
    mut query: Query<(&mut Transform, &PatternComponent), With<Dot>>,
) {
    for (mut transform, pattern_component) in query.iter_mut() {
        let mut position = pattern_component.get_pattern().get_vector(time.elapsed_secs());
        position = position * visualizer_settings.get_unit_size();
        transform.translation.x = position.x;
        transform.translation.y = position.y;
    }
}

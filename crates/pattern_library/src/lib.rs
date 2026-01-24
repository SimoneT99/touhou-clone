//module definition
mod pattern_library;
mod builder;

//module exposition
pub use crate::pattern_library::patterns::{
    CircularPattern,
    EllipsalPattern,
    LemniscateBernulliPattern,
    RosePattern,
    HearthPattern,
};

pub use crate::pattern_library::BidimensionalPattern;

// Builder pattern
pub use crate::builder::{PatternBuilder, StandardPatternBuilder};

// Prelude per import conveniente (opzionale)
pub mod prelude {
    pub use crate::pattern_library::{PatternsCartesian, BidimensionalPattern, PatternParameters};
    pub use crate::builder::{PatternBuilder, StandardPatternBuilder};
    pub use crate::pattern_library::patterns::{
        CircularPattern,
        EllipsalPattern,
        LemniscateBernulliPattern,
        RosePattern,
        HearthPattern,
    };
}

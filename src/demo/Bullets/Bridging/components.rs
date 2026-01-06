use bevy::{math::Affine2, prelude::*};

/// Component that holds a bridging matrix for transforming canonical movements to local space.
/// NOTE: very inefficent, it's 512 bytes for each accumulator, a better approach should be used in the future.
/// Possible solutions: flyweight pattern, shared resources, etc...
#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct BridgingData {
    ignore_scale: bool,
    ignore_rotation: bool,
    affine_matrix: Affine2,
}

impl BridgingData {
    pub fn new(ignore_scale: bool, ignore_rotation: bool, affine_matrix: Affine2) -> Self {
        Self {
            ignore_scale,
            ignore_rotation,
            affine_matrix,
        }
    }

    pub fn from_translation(translation: Vec2) -> Self {
        let affine_matrix = Affine2::from_translation(translation);
        return Self {
            ignore_scale: false,
            ignore_rotation: false,
            affine_matrix,
        };
    }

    pub fn get_local_point(&self, canonical_vector: Vec2) -> Vec2 {
        let transformed = self.affine_matrix.transform_point2(canonical_vector);
        return transformed;
    }

    pub fn get_local_vector(&self, canonical_vector: Vec2) -> Vec2 {
        let transformed = self.affine_matrix.transform_vector2(canonical_vector);
        return transformed;
    }

    //getter and setters

    pub fn get_affine_matrix(&self) -> Affine2 {
        self.affine_matrix
    }

    pub fn set_affine_matrix(&mut self, affine_matrix: Affine2) {
        self.affine_matrix = affine_matrix;
    }

    pub fn get_ignore_scale(&self) -> bool {
        return self.ignore_scale;
    }

    pub fn set_ignore_scale(&mut self, ignore_scale: bool) {
        self.ignore_scale = ignore_scale;
    }

    pub fn get_ignore_rotation(&self) -> bool {
        return self.ignore_rotation;
    }

    pub fn set_ignore_rotation(&mut self, ignore_rotation: bool) {
        self.ignore_rotation = ignore_rotation;
    }
}

impl Default for BridgingData {
    fn default() -> Self {
        Self {
            ignore_scale: false,
            ignore_rotation: false,
            affine_matrix: Affine2::IDENTITY,
        }
    }
}

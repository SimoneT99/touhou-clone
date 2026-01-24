use bevy::prelude::*;

const UNIT_SIZE: f32 = 100.0;
const BIG_CELLS: u32 = 10;
const SUBDIVISION_FACTOR: f32 = 10.0;
const DRAW_GIZMOS: bool = true;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        Startup,
        (
            setup_settings,
        )
    );
}

#[derive(Resource, Reflect)]
#[reflect(Resource)]
pub struct VisualizerSettings {
    unit_size: f32,
    big_cells: u32,
    subdivision_factor: f32,
    draw_gizmos: bool,
}

impl VisualizerSettings {
    fn new() -> Self {
        Self {
            unit_size: UNIT_SIZE,
            big_cells: BIG_CELLS,
            subdivision_factor: SUBDIVISION_FACTOR,
            draw_gizmos: DRAW_GIZMOS,
        }
    }

    pub fn get_small_cell(&self) -> (u32, f32) {
        let cells = (self.big_cells as f32 * self.subdivision_factor) as u32;
        let size = self.unit_size as f32 / self.subdivision_factor;
        return (cells, size);
    }

    pub fn get_large_cells(&self) -> (u32, f32) {
        return (self.big_cells as u32, self.unit_size as f32);
    }

    pub fn get_unit_size(&self) -> f32 {
        self.unit_size
    }

    pub fn get_draw_gizmos(&self) -> bool {
        self.draw_gizmos
    }

    pub fn set_large_cells(&mut self, cells: u32) {
        self.big_cells = cells;
    }


    pub fn set_unit_size(&mut self, size: f32) {
        self.unit_size = size;
    }

    pub fn get_subdivision_factor(&self) -> f32 {
        self.subdivision_factor
    }

    pub fn set_subdivision_factor(&mut self, factor: f32) {
        self.subdivision_factor = factor;
    }

    pub fn set_draw_gizmos(&mut self, draw: bool) {
        self.draw_gizmos = draw;
    }

}

fn setup_settings(mut commands: Commands) {
    commands.insert_resource(VisualizerSettings::new());
}

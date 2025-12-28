pub trait SpeedCalculation {
    fn get_speed(&self) -> f32;
    fn update(&mut self, delta_time: f32) -> ();
    fn reset(&mut self) -> ();
}

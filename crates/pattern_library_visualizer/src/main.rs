use bevy::app::AppExit;
use pattern_library_visualizer::start;
use std::path::Path;
use std::{collections::HashMap};

const SETTINGS_FILE: &str = "settings.ini";

#[macro_use]
extern crate ini;

#[derive(Debug)]
struct Settings {
    // Aggiungi qui i campi necessari, esempio:
    // window_width: u32,
    // window_height: u32,
    // fullscreen: bool,
    pattern: String,
}

impl Settings {
    fn from_map(map: &HashMap<String, HashMap<String, Option<String>>>) -> Self {
        let pattern = map["pattern"]["pattern"].clone().unwrap();
        Settings {
            pattern,
        }
    }
}

fn main() -> AppExit {
    let settings_path = Path::new(SETTINGS_FILE);
    let map = ini!(SETTINGS_FILE);

    print!("Loaded settings: {:?}\n", map);

    let settings = Settings::from_map(
        &map
    );

    start(Some(settings.pattern));
    AppExit::Success
}

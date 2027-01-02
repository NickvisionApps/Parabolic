pub mod controls;
pub mod helpers;
pub mod views;

use crate::views::main::MainView;
use windows_reactor::App;

pub fn run() {
    App::run_component::<MainView>(()).expect("failed to run the app");
}

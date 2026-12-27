pub mod views;

use crate::views::main_view::MainView;
use windows_reactor::App;

pub fn run() {
    App::run_component::<MainView>(()).unwrap();
}

pub mod application;
pub mod controls;
pub mod helpers;
pub mod views;

use crate::application::PrbApplication;
use adw::{gtk::gio, prelude::*};
use parabolic_core::app;
use std::env;

pub fn run() {
    let executable = env::current_exe().expect("finding the executable failed");
    let directory = executable
        .parent()
        .expect("finding the executable directory failed");
    gio::resources_register(
        &gio::Resource::load(
            match *app::DEPLOYMENT_MODE {
                app::DeploymentMode::AppImage | app::DeploymentMode::Flatpak => {
                    directory.join("..").join("share").join(app::ID)
                }
                app::DeploymentMode::Local
                | app::DeploymentMode::MacOsBundle
                | app::DeploymentMode::Wsl => directory.to_owned(),
            }
            .join(format!("{}.gresource", app::ID)),
        )
        .expect("loading the resources failed"),
    );
    PrbApplication::new().run();
}

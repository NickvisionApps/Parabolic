#![cfg_attr(windows, windows_subsystem = "windows")]

mod views;

use crate::views::main_window::MainWindow;
use gpui_kit::{
    AppContext, TaskExt, WindowOptions, application, assets::Assets, init, open_window,
};

fn main() {
    application().with_assets(Assets).run(|cx| {
        init(cx);
        open_window(WindowOptions::default(), cx, |_, cx| cx.new(|_| MainWindow))
            .detach_and_log_err(cx);
    });
}

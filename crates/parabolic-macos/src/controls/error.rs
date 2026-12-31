use objc2::{MainThreadMarker, MainThreadOnly, rc::Retained};
use objc2_app_kit::{NSAlert, NSAlertStyle, NSApplication};
use objc2_foundation::NSString;
use parabolic_core::translation;
use std::fmt::Display;

#[derive(Debug)]
pub struct ErrorAlert {
    alert: Retained<NSAlert>,
}

impl ErrorAlert {
    pub fn new(error: &impl Display, mtm: MainThreadMarker) -> Self {
        let this = Self {
            alert: NSAlert::new(mtm),
        };
        this.alert.setAlertStyle(NSAlertStyle::Critical);
        this.alert
            .setMessageText(&NSString::from_str(&translation::_g("Error")));
        this.alert
            .setInformativeText(&NSString::from_str(&error.to_string()));
        this
    }

    pub fn run(&self) {
        if let Some(window) = NSApplication::sharedApplication(self.alert.mtm()).mainWindow() {
            self.alert
                .beginSheetModalForWindow_completionHandler(&window, None);
        } else {
            self.alert.runModal();
        }
    }
}

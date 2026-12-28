use objc2::MainThreadMarker;
use objc2_app_kit::{NSAlert, NSAlertStyle};
use objc2_foundation::NSString;
use parabolic_core::translation;

pub fn show_error_alert(error: impl AsRef<str>, mtm: MainThreadMarker) {
    let alert = NSAlert::new(mtm);
    alert.setAlertStyle(NSAlertStyle::Critical);
    alert.setMessageText(&NSString::from_str(&translation::_g("Error")));
    alert.setInformativeText(&NSString::from_str(error.as_ref()));
    alert.runModal();
}

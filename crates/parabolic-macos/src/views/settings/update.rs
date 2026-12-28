use crate::{
    controls::settings::{SettingsDialogControllerRow, settings_view},
    error,
};
use objc2::{MainThreadOnly, define_class, msg_send, rc::Retained, runtime::AnyObject, sel};
use objc2_app_kit::{NSButton, NSControlStateValueOff, NSControlStateValueOn, NSViewController};
use objc2_foundation::{MainThreadMarker, NSObjectProtocol, NSString};
use parabolic_core::{config, translation};

define_class!(
    #[unsafe(super = NSViewController)]
    #[thread_kind = MainThreadOnly]
    #[derive(Debug)]
    pub struct UpdateViewController;

    unsafe impl NSObjectProtocol for UpdateViewController {}

    impl UpdateViewController {
        #[unsafe(method(allowPreviewUpdatesChanged:))]
        fn allow_preview_updates_changed(&self, sender: &NSButton) {
            match config::update_options() {
                Ok(mut options) => {
                    options.set_allow_preview_updates(sender.state() == NSControlStateValueOn);
                    if let Err(error) = config::set_update_options(options) {
                        error::show_error_alert(error.to_string(), self.mtm());
                    }
                }
                Err(error) => {
                    error::show_error_alert(error.to_string(), self.mtm());
                }
            };
        }

        #[unsafe(method(automaticallyCheckForUpdatesChanged:))]
        fn automatically_check_for_updates_changed(&self, sender: &NSButton) {
            match config::update_options() {
                Ok(mut options) => {
                    options.set_automatically_check_for_updates(
                        sender.state() == NSControlStateValueOn,
                    );
                    if let Err(error) = config::set_update_options(options) {
                        error::show_error_alert(error.to_string(), self.mtm());
                    }
                }
                Err(error) => {
                    error::show_error_alert(error.to_string(), self.mtm());
                }
            };
        }

        #[unsafe(method(loadView))]
        fn load_view(&self) {
            let target: &AnyObject = self;
            match config::update_options() {
                Ok(options) => {
                    let automatically_check_for_updates_checkbox = unsafe {
                        NSButton::checkboxWithTitle_target_action(
                            &NSString::from_str(&translation::_g(
                                "Automatically Check for Updates",
                            )),
                            Some(target),
                            Some(sel!(automaticallyCheckForUpdatesChanged:)),
                            self.mtm(),
                        )
                    };
                    automatically_check_for_updates_checkbox.setState(
                        if options.automatically_check_for_updates() {
                            NSControlStateValueOn
                        } else {
                            NSControlStateValueOff
                        },
                    );
                    let allow_preview_updates_checkbox = unsafe {
                        NSButton::checkboxWithTitle_target_action(
                            &NSString::from_str(&translation::_g("Allow Preview Updates")),
                            Some(target),
                            Some(sel!(allowPreviewUpdatesChanged:)),
                            self.mtm(),
                        )
                    };
                    allow_preview_updates_checkbox.setState(if options.allow_preview_updates() {
                        NSControlStateValueOn
                    } else {
                        NSControlStateValueOff
                    });
                    self.setView(&settings_view(
                        &[
                            SettingsDialogControllerRow::new(
                                &automatically_check_for_updates_checkbox,
                                None,
                                None,
                            ),
                            SettingsDialogControllerRow::new(
                                &allow_preview_updates_checkbox,
                                None,
                                None,
                            ),
                        ],
                        None,
                        self.mtm(),
                    ))
                }
                Err(error) => {
                    error::show_error_alert(error.to_string(), self.mtm());
                    self.setView(&settings_view(&[], None, self.mtm()))
                }
            }
        }
    }
);

impl UpdateViewController {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(());
        unsafe { msg_send![super(this), init] }
    }
}

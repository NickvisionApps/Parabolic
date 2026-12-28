use crate::{
    controls::{
        number_control::NumberControl,
        settings::{SettingsDialogControllerRow, settings_view},
    },
    error,
};
use objc2::{
    MainThreadOnly, define_class, msg_send,
    rc::Retained,
    runtime::{AnyObject, ProtocolObject},
    sel,
};
use objc2_app_kit::{
    NSButton, NSControlStateValueOff, NSControlStateValueOn, NSControlTextEditingDelegate,
    NSTextField, NSTextFieldDelegate, NSViewController,
};
use objc2_foundation::{MainThreadMarker, NSNotification, NSObjectProtocol, NSString};
use parabolic_core::{config, translation};

define_class!(
    #[unsafe(super = NSViewController)]
    #[thread_kind = MainThreadOnly]
    #[derive(Debug)]
    pub struct DownloadViewController;

    unsafe impl NSObjectProtocol for DownloadViewController {}

    unsafe impl NSControlTextEditingDelegate for DownloadViewController {
        #[unsafe(method(controlTextDidChange:))]
        fn control_text_did_change(&self, notification: &NSNotification) {
            if let Some(field) = notification
                .object()
                .and_then(|object| object.downcast::<NSTextField>().ok())
            {
                match config::download_options() {
                    Ok(mut options) => {
                        options.set_ytdlp_arguments(field.stringValue().to_string());
                        if let Err(error) = config::set_download_options(options) {
                            error::show_error_alert(error.to_string(), self.mtm());
                        }
                    }
                    Err(error) => {
                        error::show_error_alert(error.to_string(), self.mtm());
                    }
                };
            }
        }
    }

    unsafe impl NSTextFieldDelegate for DownloadViewController {}

    impl DownloadViewController {
        #[unsafe(method(loadView))]
        fn load_view(&self) {
            let target: &AnyObject = self;
            match config::download_options() {
                Ok(options) => {
                    let max_downloads_control = NumberControl::new(
                        options.max_number_of_active_downloads(),
                        1..=10,
                        1,
                        250.0,
                        self,
                        sel!(maxDownloadsChanged:),
                        self.mtm(),
                    );
                    let overwrite_existing_files_checkbox = unsafe {
                        NSButton::checkboxWithTitle_target_action(
                            &NSString::from_str(&translation::_g("Overwrite Existing Files")),
                            Some(target),
                            Some(sel!(overwriteExistingFilesChanged:)),
                            self.mtm(),
                        )
                    };
                    overwrite_existing_files_checkbox.setState(
                        if options.overwrite_existing_files() {
                            NSControlStateValueOn
                        } else {
                            NSControlStateValueOff
                        },
                    );
                    let prevent_suspend_checkbox = unsafe {
                        NSButton::checkboxWithTitle_target_action(
                            &NSString::from_str(&translation::_g("Prevent Suspend")),
                            Some(target),
                            Some(sel!(preventSuspendChanged:)),
                            self.mtm(),
                        )
                    };
                    prevent_suspend_checkbox.setState(if options.prevent_suspend() {
                        NSControlStateValueOn
                    } else {
                        NSControlStateValueOff
                    });
                    let ytdlp_arguments_field = NSTextField::textFieldWithString(
                        &NSString::from_str(options.ytdlp_arguments()),
                        self.mtm(),
                    );
                    unsafe {
                        ytdlp_arguments_field.setDelegate(Some(ProtocolObject::from_ref(self)))
                    };
                    ytdlp_arguments_field
                        .widthAnchor()
                        .constraintEqualToConstant(250.0)
                        .setActive(true);
                    self.setView(&settings_view(
                        &[
                            SettingsDialogControllerRow::new(
                                &max_downloads_control,
                                Some(&NSTextField::labelWithString(
                                    &NSString::from_str(&translation::_g(
                                        "Max Number of Running Downloads:",
                                    )),
                                    self.mtm(),
                                )),
                                None,
                            ),
                            SettingsDialogControllerRow::new(
                                &overwrite_existing_files_checkbox,
                                None,
                                None,
                            ),
                            SettingsDialogControllerRow::new(
                                &prevent_suspend_checkbox,
                                None,
                                Some(translation::_g(
                                    "Keep your computer awake while downloads are running.",
                                )),
                            ),
                            SettingsDialogControllerRow::new(
                                &ytdlp_arguments_field,
                                Some(&NSTextField::labelWithString(
                                    &NSString::from_str(&translation::_g("yt-dlp Arguments:")),
                                    self.mtm(),
                                )),
                                Some(translation::_g(
                                    "Extra arguments to pass to yt-dlp while downloading.",
                                )),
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

        #[unsafe(method(maxDownloadsChanged:))]
        fn max_downloads_changed(&self, sender: &NumberControl) {
            match config::download_options() {
                Ok(mut options) => {
                    options.set_max_number_of_active_downloads(sender.value());
                    if let Err(error) = config::set_download_options(options) {
                        error::show_error_alert(error.to_string(), self.mtm());
                    }
                }
                Err(error) => {
                    error::show_error_alert(error.to_string(), self.mtm());
                }
            };
        }

        #[unsafe(method(overwriteExistingFilesChanged:))]
        fn overwrite_existing_files_changed(&self, sender: &NSButton) {
            match config::download_options() {
                Ok(mut options) => {
                    options.set_overwrite_existing_files(sender.state() == NSControlStateValueOn);
                    if let Err(error) = config::set_download_options(options) {
                        error::show_error_alert(error.to_string(), self.mtm());
                    }
                }
                Err(error) => {
                    error::show_error_alert(error.to_string(), self.mtm());
                }
            };
        }

        #[unsafe(method(preventSuspendChanged:))]
        fn prevent_suspend_changed(&self, sender: &NSButton) {
            match config::download_options() {
                Ok(mut options) => {
                    options.set_prevent_suspend(sender.state() == NSControlStateValueOn);
                    if let Err(error) = config::set_download_options(options) {
                        error::show_error_alert(error.to_string(), self.mtm());
                    }
                }
                Err(error) => {
                    error::show_error_alert(error.to_string(), self.mtm());
                }
            };
        }
    }
);

impl DownloadViewController {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(());
        unsafe { msg_send![super(this), init] }
    }
}

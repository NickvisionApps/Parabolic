use crate::controls::{
    error,
    number::NumberControl,
    settings::{SettingsDialogControllerRow, settings_view},
};
use objc2::{
    DefinedClass, MainThreadOnly, define_class, msg_send,
    rc::Retained,
    runtime::{AnyObject, ProtocolObject},
    sel,
};
use objc2_app_kit::{
    NSButton, NSControlStateValueOff, NSControlStateValueOn, NSControlTextEditingDelegate,
    NSStackView, NSTextField, NSTextFieldDelegate, NSView, NSViewController,
};
use objc2_foundation::{MainThreadMarker, NSArray, NSNotification, NSObjectProtocol, NSString};
use parabolic_core::{config, translation};
use std::cell::OnceCell;

#[derive(Debug, Default)]
pub struct Ivars {
    speed_limit_control: OnceCell<Retained<NumberControl>>,
}

define_class!(
    #[unsafe(super = NSViewController)]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    #[derive(Debug)]
    pub struct DownloadViewController;

    unsafe impl NSObjectProtocol for DownloadViewController {}

    unsafe impl NSControlTextEditingDelegate for DownloadViewController {
        #[unsafe(method(controlTextDidChange:))]
        fn control_text_did_change(&self, notification: &NSNotification) {
            if let Some(field) = notification
                .object()
                .and_then(|object| object.downcast::<NSTextField>().ok())
                && let Err(error) = config::download_options().and_then(|mut options| {
                    options.set_ytdlp_arguments(field.stringValue().to_string());
                    config::set_download_options(options)
                })
            {
                error::show_error_alert(error.to_string(), self.mtm());
            }
        }
    }

    unsafe impl NSTextFieldDelegate for DownloadViewController {}

    impl DownloadViewController {
        #[unsafe(method(limitDownloadSpeedChanged:))]
        fn limit_download_speed_changed(&self, sender: &NSButton) {
            if let Some(speed_limit_control) = self.ivars().speed_limit_control.get() {
                let enabled = sender.state() == NSControlStateValueOn;
                speed_limit_control.set_enabled(enabled);
                self.save_speed_limit(enabled.then(|| speed_limit_control.value()));
            }
        }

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
                    let limit_download_speed_checkbox = unsafe {
                        NSButton::checkboxWithTitle_target_action(
                            &NSString::from_str(&translation::_g("Limit Download Speed")),
                            Some(target),
                            Some(sel!(limitDownloadSpeedChanged:)),
                            self.mtm(),
                        )
                    };
                    limit_download_speed_checkbox.setState(if options.speed_limit().is_some() {
                        NSControlStateValueOn
                    } else {
                        NSControlStateValueOff
                    });
                    let speed_limit_control = self.ivars().speed_limit_control.get_or_init(|| {
                        NumberControl::new(
                            options.speed_limit().unwrap_or(1024),
                            512..=10240,
                            512,
                            90.0,
                            self,
                            sel!(speedLimitChanged:),
                            self.mtm(),
                        )
                    });
                    let speed_limit_row = NSStackView::stackViewWithViews(
                        &NSArray::from_slice(&[
                            &limit_download_speed_checkbox as &NSView,
                            speed_limit_control,
                            &NSTextField::labelWithString(
                                &NSString::from_str(&translation::_g("KiB/s")),
                                self.mtm(),
                            ),
                        ]),
                        self.mtm(),
                    );
                    speed_limit_control.set_enabled(options.speed_limit().is_some());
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
                    let translate_metadata_checkbox = unsafe {
                        NSButton::checkboxWithTitle_target_action(
                            &NSString::from_str(&translation::_g(
                                "Translate Metadata and Chapters",
                            )),
                            Some(target),
                            Some(sel!(translateMetadataChanged:)),
                            self.mtm(),
                        )
                    };
                    translate_metadata_checkbox.setState(
                        if options.translate_metadata_and_chapters() {
                            NSControlStateValueOn
                        } else {
                            NSControlStateValueOff
                        },
                    );
                    let use_part_files_checkbox = unsafe {
                        NSButton::checkboxWithTitle_target_action(
                            &NSString::from_str(&translation::_g("Use Part Files")),
                            Some(target),
                            Some(sel!(usePartFilesChanged:)),
                            self.mtm(),
                        )
                    };
                    use_part_files_checkbox.setState(if options.use_part_files() {
                        NSControlStateValueOn
                    } else {
                        NSControlStateValueOff
                    });
                    let use_sponsorblock_checkbox = unsafe {
                        NSButton::checkboxWithTitle_target_action(
                            &NSString::from_str(&translation::_g("Use SponsorBlock")),
                            Some(target),
                            Some(sel!(useSponsorblockChanged:)),
                            self.mtm(),
                        )
                    };
                    use_sponsorblock_checkbox.setState(if options.use_sponsorblock() {
                        NSControlStateValueOn
                    } else {
                        NSControlStateValueOff
                    });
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
                            SettingsDialogControllerRow::new(&speed_limit_row, None, None),
                            SettingsDialogControllerRow::new(
                                &prevent_suspend_checkbox,
                                None,
                                Some(translation::_g(
                                    "Keep your computer awake while downloads are running.",
                                )),
                            ),
                            SettingsDialogControllerRow::new(
                                &overwrite_existing_files_checkbox,
                                None,
                                None,
                            ),
                            SettingsDialogControllerRow::new(
                                &use_part_files_checkbox,
                                None,
                                Some(translation::_g(
                                    "Keep unfinished downloads in separate .part files.",
                                )),
                            ),
                            SettingsDialogControllerRow::new(
                                &use_sponsorblock_checkbox,
                                None,
                                Some(translation::_g(
                                    "Cut sponsors, intros and other extras out of YouTube videos.",
                                )),
                            ),
                            SettingsDialogControllerRow::new(
                                &translate_metadata_checkbox,
                                None,
                                Some(translation::_g(
                                    "Request YouTube titles and chapters in the app's language.",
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
            if let Err(error) = config::download_options().and_then(|mut options| {
                options.set_max_number_of_active_downloads(sender.value());
                config::set_download_options(options)
            }) {
                error::show_error_alert(error.to_string(), self.mtm());
            }
        }

        #[unsafe(method(overwriteExistingFilesChanged:))]
        fn overwrite_existing_files_changed(&self, sender: &NSButton) {
            if let Err(error) = config::download_options().and_then(|mut options| {
                options.set_overwrite_existing_files(sender.state() == NSControlStateValueOn);
                config::set_download_options(options)
            }) {
                error::show_error_alert(error.to_string(), self.mtm());
            }
        }

        #[unsafe(method(preventSuspendChanged:))]
        fn prevent_suspend_changed(&self, sender: &NSButton) {
            if let Err(error) = config::download_options().and_then(|mut options| {
                options.set_prevent_suspend(sender.state() == NSControlStateValueOn);
                config::set_download_options(options)
            }) {
                error::show_error_alert(error.to_string(), self.mtm());
            }
        }

        #[unsafe(method(speedLimitChanged:))]
        fn speed_limit_changed(&self, sender: &NumberControl) {
            self.save_speed_limit(Some(sender.value()));
        }

        #[unsafe(method(translateMetadataChanged:))]
        fn translate_metadata_changed(&self, sender: &NSButton) {
            if let Err(error) = config::download_options().and_then(|mut options| {
                options
                    .set_translate_metadata_and_chapters(sender.state() == NSControlStateValueOn);
                config::set_download_options(options)
            }) {
                error::show_error_alert(error.to_string(), self.mtm());
            }
        }

        #[unsafe(method(usePartFilesChanged:))]
        fn use_part_files_changed(&self, sender: &NSButton) {
            if let Err(error) = config::download_options().and_then(|mut options| {
                options.set_use_part_files(sender.state() == NSControlStateValueOn);
                config::set_download_options(options)
            }) {
                error::show_error_alert(error.to_string(), self.mtm());
            }
        }

        #[unsafe(method(useSponsorblockChanged:))]
        fn use_sponsorblock_changed(&self, sender: &NSButton) {
            if let Err(error) = config::download_options().and_then(|mut options| {
                options.set_use_sponsorblock(sender.state() == NSControlStateValueOn);
                config::set_download_options(options)
            }) {
                error::show_error_alert(error.to_string(), self.mtm());
            }
        }
    }
);

impl DownloadViewController {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Ivars::default());
        unsafe { msg_send![super(this), init] }
    }

    fn save_speed_limit(&self, value: Option<i32>) {
        if let Err(error) = config::download_options().and_then(|mut options| {
            options.set_speed_limit(value);
            config::set_download_options(options)
        }) {
            error::show_error_alert(error.to_string(), self.mtm());
        }
    }
}

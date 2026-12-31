use crate::{
    controls::{
        error::ErrorAlert,
        number::NumberControl,
        settings::{SettingsDialogControllerRow, settings_view},
    },
    helpers::traits::NSButtonExt,
};
use objc2::{
    DefinedClass, MainThreadOnly, define_class, msg_send,
    rc::Retained,
    runtime::{AnyObject, ProtocolObject},
    sel,
};
use objc2_app_kit::{
    NSButton, NSControlStateValueOn, NSControlTextEditingDelegate, NSStackView, NSTextField,
    NSTextFieldDelegate, NSView, NSViewController,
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
        fn on_control_text_did_change(&self, notification: &NSNotification) {
            if let Some(field) = notification
                .object()
                .and_then(|object| object.downcast::<NSTextField>().ok())
                && let Err(error) = config::download_options().and_then(|mut options| {
                    options.set_ytdlp_arguments(field.stringValue().to_string());
                    config::set_download_options(options)
                })
            {
                ErrorAlert::new(error.to_string(), self.mtm()).run();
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
                    let limit_download_speed_checkbox = NSButton::checkbox(
                        &translation::_g("Limit Download Speed"),
                        options.speed_limit().is_some(),
                        target,
                        sel!(limitDownloadSpeedChanged:),
                        self.mtm(),
                    );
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
                    let overwrite_existing_files_checkbox = NSButton::checkbox(
                        &translation::_g("Overwrite Existing Files"),
                        options.overwrite_existing_files(),
                        target,
                        sel!(overwriteExistingFilesChanged:),
                        self.mtm(),
                    );
                    let prevent_suspend_checkbox = NSButton::checkbox(
                        &translation::_g("Prevent Suspend"),
                        options.prevent_suspend(),
                        target,
                        sel!(preventSuspendChanged:),
                        self.mtm(),
                    );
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
                    let translate_metadata_checkbox = NSButton::checkbox(
                        &translation::_g("Translate Metadata and Chapters"),
                        options.translate_metadata_and_chapters(),
                        target,
                        sel!(translateMetadataChanged:),
                        self.mtm(),
                    );
                    let use_part_files_checkbox = NSButton::checkbox(
                        &translation::_g("Use Part Files"),
                        options.use_part_files(),
                        target,
                        sel!(usePartFilesChanged:),
                        self.mtm(),
                    );
                    let use_sponsorblock_checkbox = NSButton::checkbox(
                        &translation::_g("Use SponsorBlock"),
                        options.use_sponsorblock(),
                        target,
                        sel!(useSponsorblockChanged:),
                        self.mtm(),
                    );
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
                    ErrorAlert::new(error.to_string(), self.mtm()).run();
                    self.setView(&settings_view(&[], None, self.mtm()))
                }
            }
        }

        #[unsafe(method(limitDownloadSpeedChanged:))]
        fn on_limit_download_speed_changed(&self, sender: &NSButton) {
            if let Some(speed_limit_control) = self.ivars().speed_limit_control.get() {
                let enabled = sender.state() == NSControlStateValueOn;
                speed_limit_control.set_enabled(enabled);
                self.save_speed_limit(enabled.then(|| speed_limit_control.value()));
            }
        }

        #[unsafe(method(maxDownloadsChanged:))]
        fn on_max_downloads_changed(&self, sender: &NumberControl) {
            if let Err(error) = config::download_options().and_then(|mut options| {
                options.set_max_number_of_active_downloads(sender.value());
                config::set_download_options(options)
            }) {
                ErrorAlert::new(error.to_string(), self.mtm()).run();
            }
        }

        #[unsafe(method(overwriteExistingFilesChanged:))]
        fn on_overwrite_existing_files_changed(&self, sender: &NSButton) {
            if let Err(error) = config::download_options().and_then(|mut options| {
                options.set_overwrite_existing_files(sender.state() == NSControlStateValueOn);
                config::set_download_options(options)
            }) {
                ErrorAlert::new(error.to_string(), self.mtm()).run();
            }
        }

        #[unsafe(method(preventSuspendChanged:))]
        fn on_prevent_suspend_changed(&self, sender: &NSButton) {
            if let Err(error) = config::download_options().and_then(|mut options| {
                options.set_prevent_suspend(sender.state() == NSControlStateValueOn);
                config::set_download_options(options)
            }) {
                ErrorAlert::new(error.to_string(), self.mtm()).run();
            }
        }

        #[unsafe(method(speedLimitChanged:))]
        fn on_speed_limit_changed(&self, sender: &NumberControl) {
            self.save_speed_limit(Some(sender.value()));
        }

        #[unsafe(method(translateMetadataChanged:))]
        fn on_translate_metadata_changed(&self, sender: &NSButton) {
            if let Err(error) = config::download_options().and_then(|mut options| {
                options
                    .set_translate_metadata_and_chapters(sender.state() == NSControlStateValueOn);
                config::set_download_options(options)
            }) {
                ErrorAlert::new(error.to_string(), self.mtm()).run();
            }
        }

        #[unsafe(method(usePartFilesChanged:))]
        fn on_use_part_files_changed(&self, sender: &NSButton) {
            if let Err(error) = config::download_options().and_then(|mut options| {
                options.set_use_part_files(sender.state() == NSControlStateValueOn);
                config::set_download_options(options)
            }) {
                ErrorAlert::new(error.to_string(), self.mtm()).run();
            }
        }

        #[unsafe(method(useSponsorblockChanged:))]
        fn on_use_sponsorblock_changed(&self, sender: &NSButton) {
            if let Err(error) = config::download_options().and_then(|mut options| {
                options.set_use_sponsorblock(sender.state() == NSControlStateValueOn);
                config::set_download_options(options)
            }) {
                ErrorAlert::new(error.to_string(), self.mtm()).run();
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
            ErrorAlert::new(error.to_string(), self.mtm()).run();
        }
    }
}

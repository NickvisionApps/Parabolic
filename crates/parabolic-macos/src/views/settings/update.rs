use crate::{
    controls::{
        error::ErrorAlert,
        settings::{SettingsDialogControllerRow, settings_view},
    },
    helpers::traits::NSButtonExt,
};
use objc2::{MainThreadOnly, define_class, msg_send, rc::Retained, runtime::AnyObject, sel};
use objc2_app_kit::{NSApplication, NSButton, NSControlStateValueOn, NSViewController};
use objc2_foundation::{MainThreadMarker, NSObjectProtocol};
use parabolic_core::{config::Configure, translation, update};

define_class!(
    #[unsafe(super = NSViewController)]
    #[thread_kind = MainThreadOnly]
    #[derive(Debug)]
    pub struct UpdateViewController;

    unsafe impl NSObjectProtocol for UpdateViewController {}

    impl UpdateViewController {
        #[unsafe(method(loadView))]
        fn load_view(&self) {
            let target: &AnyObject = self;
            match update::Options::load() {
                Ok(options) => {
                    let automatically_check_for_updates_checkbox = NSButton::checkbox(
                        &translation::_g("Automatically Check for Updates"),
                        options.automatically_check_for_updates(),
                        target,
                        sel!(automaticallyCheckForUpdatesChanged:),
                        self.mtm(),
                    );
                    let allow_preview_updates_checkbox = NSButton::checkbox(
                        &translation::_g("Allow Preview Updates"),
                        options.allow_preview_updates(),
                        target,
                        sel!(allowPreviewUpdatesChanged:),
                        self.mtm(),
                    );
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
                                Some(translation::_g(
                                    "Include preview versions of the app and its dependencies, such as yt-dlp nightly builds.",
                                )),
                            ),
                        ],
                        None,
                        self.mtm(),
                    ))
                }
                Err(error) => {
                    ErrorAlert::new(&error, self.mtm()).run(
                        NSApplication::sharedApplication(self.mtm())
                            .mainWindow()
                            .as_deref(),
                    );
                    self.setView(&settings_view(&[], None, self.mtm()))
                }
            }
        }

        #[unsafe(method(allowPreviewUpdatesChanged:))]
        fn on_allow_preview_updates_changed(&self, sender: &NSButton) {
            if let Err(error) = update::Options::configure(|options| {
                options.set_allow_preview_updates(sender.state() == NSControlStateValueOn)
            }) {
                ErrorAlert::new(&error, self.mtm()).run(self.view().window().as_deref());
            }
        }

        #[unsafe(method(automaticallyCheckForUpdatesChanged:))]
        fn on_automatically_check_for_updates_changed(&self, sender: &NSButton) {
            if let Err(error) = update::Options::configure(|options| {
                options
                    .set_automatically_check_for_updates(sender.state() == NSControlStateValueOn);
            }) {
                ErrorAlert::new(&error, self.mtm()).run(self.view().window().as_deref());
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

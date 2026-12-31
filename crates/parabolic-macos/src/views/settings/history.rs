use crate::{
    controls::{
        error::ErrorAlert,
        settings::{SettingsDialogControllerRow, settings_view},
    },
    helpers::traits::NSPopUpButtonExt,
};
use objc2::{MainThreadOnly, define_class, msg_send, rc::Retained, sel};
use objc2_app_kit::{NSPopUpButton, NSTextField, NSViewController};
use objc2_foundation::{MainThreadMarker, NSObjectProtocol, NSString};
use parabolic_core::{config, history::Length, translation};

define_class!(
    #[unsafe(super = NSViewController)]
    #[thread_kind = MainThreadOnly]
    #[derive(Debug)]
    pub struct HistoryViewController;

    unsafe impl NSObjectProtocol for HistoryViewController {}

    impl HistoryViewController {
        #[unsafe(method(loadView))]
        fn load_view(&self) {
            match config::history_options() {
                Ok(options) => {
                    let length_popup = NSPopUpButton::with_variant(
                        options.length(),
                        self,
                        sel!(lengthChanged:),
                        self.mtm(),
                    );
                    self.setView(&settings_view(
                        &[SettingsDialogControllerRow::new(
                            &length_popup,
                            Some(&NSTextField::labelWithString(
                                &NSString::from_str(&translation::_g("Download History Length:")),
                                self.mtm(),
                            )),
                            None,
                        )],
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

        #[unsafe(method(lengthChanged:))]
        fn on_length_changed(&self, sender: &NSPopUpButton) {
            if let Err(error) = config::history_options().and_then(|mut options| {
                options.set_length(
                    sender
                        .selected_variant::<Length>()
                        .unwrap_or(Length::OneWeek),
                );
                config::set_history_options(options)
            }) {
                ErrorAlert::new(error.to_string(), self.mtm()).run();
            }
        }
    }
);

impl HistoryViewController {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(());
        unsafe { msg_send![super(this), init] }
    }
}

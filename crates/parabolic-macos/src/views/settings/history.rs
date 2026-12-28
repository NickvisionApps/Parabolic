use crate::{
    controls::settings::{SettingsDialogControllerRow, settings_view},
    error,
};
use objc2::{MainThreadOnly, define_class, msg_send, rc::Retained, runtime::AnyObject, sel};
use objc2_app_kit::{NSPopUpButton, NSTextField, NSViewController};
use objc2_foundation::{MainThreadMarker, NSObjectProtocol, NSRect, NSString};
use parabolic_core::{config, history::Length, translation};
use strum::VariantArray;

define_class!(
    #[unsafe(super = NSViewController)]
    #[thread_kind = MainThreadOnly]
    #[derive(Debug)]
    pub struct HistoryViewController;

    unsafe impl NSObjectProtocol for HistoryViewController {}

    impl HistoryViewController {
        #[unsafe(method(lengthChanged:))]
        fn length_changed(&self, sender: &NSPopUpButton) {
            match config::history_options() {
                Ok(mut options) => {
                    options.set_length(
                        Length::VARIANTS
                            .get(sender.indexOfSelectedItem() as usize)
                            .copied()
                            .unwrap_or(Length::OneWeek),
                    );
                    if let Err(error) = config::set_history_options(options) {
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
            match config::history_options() {
                Ok(options) => {
                    let length_popup = NSPopUpButton::initWithFrame_pullsDown(
                        NSPopUpButton::alloc(self.mtm()),
                        NSRect::default(),
                        false,
                    );
                    for length in Length::VARIANTS {
                        length_popup.addItemWithTitle(&NSString::from_str(&length.to_string()));
                    }
                    length_popup.selectItemAtIndex(
                        Length::VARIANTS
                            .iter()
                            .position(|value| *value == options.length())
                            .unwrap_or_default() as isize,
                    );
                    unsafe { length_popup.setTarget(Some(target)) };
                    unsafe { length_popup.setAction(Some(sel!(lengthChanged:))) };
                    length_popup
                        .widthAnchor()
                        .constraintEqualToConstant(250.0)
                        .setActive(true);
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
                    error::show_error_alert(error.to_string(), self.mtm());
                    self.setView(&settings_view(&[], None, self.mtm()))
                }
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

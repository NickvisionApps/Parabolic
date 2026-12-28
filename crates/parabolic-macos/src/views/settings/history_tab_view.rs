use crate::{controls::settings::settings_view, error};
use objc2::{MainThreadOnly, define_class, msg_send, rc::Retained, runtime::AnyObject};
use objc2_app_kit::NSViewController;
use objc2_foundation::{MainThreadMarker, NSObjectProtocol};
use parabolic_core::config;

define_class!(
    #[unsafe(super = NSViewController)]
    #[thread_kind = MainThreadOnly]
    #[derive(Debug)]
    pub struct HistoryTabViewController;

    unsafe impl NSObjectProtocol for HistoryTabViewController {}

    impl HistoryTabViewController {
        #[unsafe(method(loadView))]
        fn load_view(&self) {
            let target: &AnyObject = self;
            match config::history_options() {
                Ok(options) => self.setView(&settings_view(&[], self.mtm())),
                Err(error) => {
                    error::show_error_alert(error.to_string(), self.mtm());
                    self.setView(&settings_view(&[], self.mtm()))
                }
            }
        }
    }
);

impl HistoryTabViewController {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(());
        unsafe { msg_send![super(this), init] }
    }
}

use crate::{
    controls::{error, menu},
    views::{main::MainWindowController, settings::SettingsDialogController},
};
use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, rc::Retained,
    runtime::AnyObject,
};
use objc2_app_kit::{
    NSAppearance, NSAppearanceNameAqua, NSAppearanceNameDarkAqua, NSApplication,
    NSApplicationDelegate,
};
use objc2_foundation::{NSNotification, NSObject, NSObjectProtocol};
use parabolic_core::{config, translation, window::Theme};
use std::cell::OnceCell;

#[derive(Debug, Default)]
pub struct Ivars {
    main_window: OnceCell<Retained<MainWindowController>>,
    settings_dialog: OnceCell<Retained<SettingsDialogController>>,
}

define_class!(
    #[unsafe(super = NSObject)]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    #[derive(Debug)]
    pub struct AppDelegate;

    unsafe impl NSObjectProtocol for AppDelegate {}

    unsafe impl NSApplicationDelegate for AppDelegate {
        #[unsafe(method(applicationDidFinishLaunching:))]
        fn did_finish_launching(&self, _notification: &NSNotification) {
            let app = NSApplication::sharedApplication(self.mtm());
            if let Err(error) = translation::use_user_language() {
                error::show_error_alert(error.to_string(), self.mtm());
            }
            match config::window_options() {
                Ok(options) => {
                    app.setAppearance(
                        match options.theme() {
                            Theme::Light => {
                                NSAppearance::appearanceNamed(unsafe { NSAppearanceNameAqua })
                            }
                            Theme::Dark => {
                                NSAppearance::appearanceNamed(unsafe { NSAppearanceNameDarkAqua })
                            }
                            Theme::System => None,
                        }
                        .as_deref(),
                    );
                }
                Err(error) => {
                    error::show_error_alert(error.to_string(), self.mtm());
                }
            };
            self.show_main_window();
            app.activate();
        }

        #[unsafe(method(applicationShouldHandleReopen:hasVisibleWindows:))]
        fn should_handle_reopen_has_visible_windows(
            &self,
            _app: &NSApplication,
            has_visible: bool,
        ) -> bool {
            if !has_visible {
                self.show_main_window();
            }
            true
        }

        #[unsafe(method(applicationShouldTerminateAfterLastWindowClosed:))]
        fn should_terminate_after_last_window_closed(&self, _app: &NSApplication) -> bool {
            false
        }

        #[unsafe(method(applicationSupportsSecureRestorableState:))]
        fn supports_secure_restorable_state(&self, _app: &NSApplication) -> bool {
            true
        }

        #[unsafe(method(applicationWillFinishLaunching:))]
        fn will_finish_launching(&self, _notification: &NSNotification) {
            let app = NSApplication::sharedApplication(self.mtm());
            menu::set_main_menu(&app, self.mtm());
        }
    }

    impl AppDelegate {
        #[unsafe(method(openSettings:))]
        fn open_settings(&self, _sender: Option<&AnyObject>) {
            let controller = self
                .ivars()
                .settings_dialog
                .get_or_init(|| SettingsDialogController::new(self.mtm()));
            unsafe { controller.showWindow(None) };
        }
    }
);

impl AppDelegate {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Ivars::default());
        unsafe { msg_send![super(this), init] }
    }

    pub fn show_main_window(&self) {
        let controller = self
            .ivars()
            .main_window
            .get_or_init(|| MainWindowController::new(self.mtm()));
        unsafe { controller.showWindow(None) };
    }
}

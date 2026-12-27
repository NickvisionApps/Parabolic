use crate::{
    controls::menu,
    views::{main_window::MainWindowController, settings_dialog::SettingsDialogController},
};
use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, rc::Retained,
    runtime::AnyObject,
};
use objc2_app_kit::{
    NSAlert, NSAlertStyle, NSAppearance, NSAppearanceNameAqua, NSAppearanceNameDarkAqua,
    NSApplication, NSApplicationDelegate,
};
use objc2_foundation::{NSNotification, NSObject, NSObjectProtocol, NSString};
use parabolic_core::{config, translation, window::Theme};
use std::cell::OnceCell;

#[derive(Default)]
pub struct Ivars {
    main_window: OnceCell<Retained<MainWindowController>>,
    settings_dialog: OnceCell<Retained<SettingsDialogController>>,
}

define_class!(
    #[unsafe(super = NSObject)]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    pub struct AppDelegate;

    unsafe impl NSObjectProtocol for AppDelegate {}

    unsafe impl NSApplicationDelegate for AppDelegate {
        #[unsafe(method(applicationWillFinishLaunching:))]
        fn will_finish_launching(&self, _notification: &NSNotification) {
            let mtm = self.mtm();
            let app = NSApplication::sharedApplication(mtm);
            menu::set_main_menu(&app, mtm);
        }

        #[unsafe(method(applicationDidFinishLaunching:))]
        fn did_finish_launching(&self, _notification: &NSNotification) {
            let app = NSApplication::sharedApplication(self.mtm());
            match config::window_options() {
                Ok(options) => {
                    app.setAppearance(
                        match options.theme() {
                            Theme::Light => NSAppearance::appearanceNamed(unsafe { NSAppearanceNameAqua }),
                            Theme::Dark => NSAppearance::appearanceNamed(unsafe { NSAppearanceNameDarkAqua }),
                            Theme::System => None,
                        }.as_deref()
                    );
                }
                Err(error) => {
                    let alert = NSAlert::new(self.mtm());
                    alert.setAlertStyle(NSAlertStyle::Critical);
                    alert.setMessageText(&NSString::from_str(&translation::_g("Error")));
                    alert.setInformativeText(&NSString::from_str(&error.to_string()));
                    alert.runModal();
                }
            };
            self.show_main_window();
            app.activate();
        }

        #[unsafe(method(applicationShouldTerminateAfterLastWindowClosed:))]
        fn should_terminate_after_last_window_closed(&self, _app: &NSApplication) -> bool {
            false
        }

        #[unsafe(method(applicationShouldHandleReopen:hasVisibleWindows:))]
        fn should_handle_reopen_has_visible_windows(&self, _app: &NSApplication, has_visible: bool) -> bool {
            if !has_visible {
                self.show_main_window();
            }
            true
        }

        #[unsafe(method(applicationSupportsSecureRestorableState:))]
        fn supports_secure_restorable_state(&self, _app: &NSApplication) -> bool {
            true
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

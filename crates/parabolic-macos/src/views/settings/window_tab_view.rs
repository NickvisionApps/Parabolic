use crate::{
    controls::settings::{SettingsDialogControllerRow, settings_view},
    error,
};
use objc2::{MainThreadOnly, define_class, msg_send, rc::Retained, runtime::AnyObject, sel};
use objc2_app_kit::{
    NSAppearance, NSAppearanceNameAqua, NSAppearanceNameDarkAqua, NSApplication, NSPopUpButton,
    NSTextField, NSViewController,
};
use objc2_foundation::{MainThreadMarker, NSObjectProtocol, NSRect, NSString};
use parabolic_core::{config, translation, window::Theme};

define_class!(
    #[unsafe(super = NSViewController)]
    #[thread_kind = MainThreadOnly]
    #[derive(Debug)]
    pub struct WindowTabViewController;

    unsafe impl NSObjectProtocol for WindowTabViewController {}

    impl WindowTabViewController {
        #[unsafe(method(loadView))]
        fn load_view(&self) {
            let target: &AnyObject = self;
            match config::window_options() {
                Ok(options) => {
                    let theme_popup = NSPopUpButton::initWithFrame_pullsDown(
                        NSPopUpButton::alloc(self.mtm()),
                        NSRect::default(),
                        false,
                    );
                    theme_popup.addItemWithTitle(&NSString::from_str(&translation::_g("Light")));
                    theme_popup.addItemWithTitle(&NSString::from_str(&translation::_g("Dark")));
                    theme_popup.addItemWithTitle(&NSString::from_str(&translation::_g("System")));
                    theme_popup.selectItemAtIndex(match options.theme() {
                        Theme::Light => 0,
                        Theme::Dark => 1,
                        Theme::System => 2,
                    });
                    unsafe { theme_popup.setTarget(Some(target)) };
                    unsafe { theme_popup.setAction(Some(sel!(themeChanged:))) };
                    theme_popup
                        .widthAnchor()
                        .constraintEqualToConstant(250.0)
                        .setActive(true);
                    self.setView(&settings_view(
                        &[SettingsDialogControllerRow::new(
                            &theme_popup,
                            Some(&NSTextField::labelWithString(
                                &NSString::from_str(&translation::_g("Theme:")),
                                self.mtm(),
                            )),
                            None,
                        )],
                        self.mtm(),
                    ))
                }
                Err(error) => {
                    error::show_error_alert(error.to_string(), self.mtm());
                    self.setView(&settings_view(&[], self.mtm()))
                }
            }
        }

        #[unsafe(method(themeChanged:))]
        fn theme_changed(&self, sender: &NSPopUpButton) {
            match config::window_options() {
                Ok(mut options) => {
                    let app = NSApplication::sharedApplication(self.mtm());
                    let theme = match sender.indexOfSelectedItem() {
                        0 => {
                            app.setAppearance(
                                NSAppearance::appearanceNamed(unsafe { NSAppearanceNameAqua })
                                    .as_deref(),
                            );
                            Theme::Light
                        }
                        1 => {
                            app.setAppearance(
                                NSAppearance::appearanceNamed(unsafe { NSAppearanceNameDarkAqua })
                                    .as_deref(),
                            );
                            Theme::Dark
                        }
                        _ => {
                            app.setAppearance(None);
                            Theme::System
                        }
                    };
                    options.set_theme(theme);
                    if let Err(error) = config::set_window_options(options) {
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

impl WindowTabViewController {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(());
        unsafe { msg_send![super(this), init] }
    }
}

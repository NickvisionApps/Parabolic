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
use strum::VariantArray;

define_class!(
    #[unsafe(super = NSViewController)]
    #[thread_kind = MainThreadOnly]
    #[derive(Debug)]
    pub struct WindowViewController;

    unsafe impl NSObjectProtocol for WindowViewController {}

    impl WindowViewController {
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
                    for theme in Theme::VARIANTS {
                        theme_popup.addItemWithTitle(&NSString::from_str(&theme.to_string()));
                    }
                    theme_popup.selectItemAtIndex(
                        Theme::VARIANTS
                            .iter()
                            .position(|value| *value == options.theme())
                            .unwrap_or_default() as isize,
                    );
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

        #[unsafe(method(themeChanged:))]
        fn theme_changed(&self, sender: &NSPopUpButton) {
            match config::window_options() {
                Ok(mut options) => {
                    let app = NSApplication::sharedApplication(self.mtm());
                    let theme = Theme::VARIANTS
                        .get(sender.indexOfSelectedItem() as usize)
                        .copied()
                        .unwrap_or(Theme::System);
                    match theme {
                        Theme::Light => app.setAppearance(
                            NSAppearance::appearanceNamed(unsafe { NSAppearanceNameAqua })
                                .as_deref(),
                        ),
                        Theme::Dark => app.setAppearance(
                            NSAppearance::appearanceNamed(unsafe { NSAppearanceNameDarkAqua })
                                .as_deref(),
                        ),
                        Theme::System => app.setAppearance(None),
                    }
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

impl WindowViewController {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(());
        unsafe { msg_send![super(this), init] }
    }
}

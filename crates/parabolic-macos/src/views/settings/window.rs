use crate::{
    controls::{
        error::ErrorAlert,
        settings::{SettingsDialogControllerRow, settings_view},
    },
    helpers::traits::NSPopUpButtonExt,
};
use objc2::{MainThreadOnly, define_class, msg_send, rc::Retained, sel};
use objc2_app_kit::{
    NSAppearance, NSAppearanceNameAqua, NSAppearanceNameDarkAqua, NSApplication, NSPopUpButton,
    NSTextField, NSViewController,
};
use objc2_foundation::{MainThreadMarker, NSObjectProtocol, NSString};
use parabolic_core::{
    config::Configure,
    translation,
    window::{self, Theme},
};

define_class!(
    #[unsafe(super = NSViewController)]
    #[thread_kind = MainThreadOnly]
    #[derive(Debug)]
    pub struct WindowViewController;

    unsafe impl NSObjectProtocol for WindowViewController {}

    impl WindowViewController {
        #[unsafe(method(loadView))]
        fn load_view(&self) {
            match window::Options::load() {
                Ok(options) => {
                    let theme_popup = NSPopUpButton::with_variant(
                        options.theme(),
                        self,
                        sel!(themeChanged:),
                        self.mtm(),
                    );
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
                    ErrorAlert::new(&error, self.mtm()).run(
                        NSApplication::sharedApplication(self.mtm())
                            .mainWindow()
                            .as_deref(),
                    );
                    self.setView(&settings_view(&[], None, self.mtm()))
                }
            }
        }

        #[unsafe(method(themeChanged:))]
        fn on_theme_changed(&self, sender: &NSPopUpButton) {
            if let Err(error) = window::Options::configure(|options| {
                let app = NSApplication::sharedApplication(self.mtm());
                let theme = sender.selected_variant::<Theme>().unwrap_or(Theme::System);
                match theme {
                    Theme::Light => app.setAppearance(
                        NSAppearance::appearanceNamed(unsafe { NSAppearanceNameAqua }).as_deref(),
                    ),
                    Theme::Dark => app.setAppearance(
                        NSAppearance::appearanceNamed(unsafe { NSAppearanceNameDarkAqua })
                            .as_deref(),
                    ),
                    Theme::System => app.setAppearance(None),
                }
                options.set_theme(theme);
            }) {
                ErrorAlert::new(&error, self.mtm()).run(self.view().window().as_deref());
            }
        }
    }
);

impl WindowViewController {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(());
        unsafe { msg_send![super(this), init] }
    }
}

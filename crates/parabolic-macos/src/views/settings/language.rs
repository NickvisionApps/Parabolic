use crate::{
    controls::{
        error::ErrorAlert,
        settings::{SettingsDialogControllerRow, settings_view},
    },
    helpers::traits::NSControlExt,
};
use objc2::{MainThreadOnly, define_class, msg_send, rc::Retained, sel};
use objc2_app_kit::{NSApplication, NSPopUpButton, NSTextField, NSViewController};
use objc2_foundation::{MainThreadMarker, NSLocale, NSObjectProtocol, NSRect, NSString};
use parabolic_core::{config::Configure, translation};

define_class!(
    #[unsafe(super = NSViewController)]
    #[thread_kind = MainThreadOnly]
    #[derive(Debug)]
    pub struct TranslationViewController;

    unsafe impl NSObjectProtocol for TranslationViewController {}

    impl TranslationViewController {
        #[unsafe(method(loadView))]
        fn load_view(&self) {
            match translation::Options::load() {
                Ok(options) => {
                    let language_popup = NSPopUpButton::initWithFrame_pullsDown(
                        NSPopUpButton::alloc(self.mtm()),
                        NSRect::default(),
                        false,
                    );
                    language_popup
                        .addItemWithTitle(&NSString::from_str(&translation::_g("System")));
                    for language in translation::available_languages() {
                        let language_str = NSString::from_str(language);
                        let title = NSLocale::localeWithLocaleIdentifier(&language_str)
                            .localizedStringForLocaleIdentifier(&language_str);
                        language_popup.addItemWithTitle(if title.is_empty() {
                            &language_str
                        } else {
                            &title
                        });
                    }
                    language_popup.selectItemAtIndex(
                        if options.language() == translation::FOLLOW_SYSTEM_LANGUAGE {
                            0
                        } else {
                            translation::available_languages()
                                .iter()
                                .position(|language| language == options.language())
                                .and_then(|index| isize::try_from(index + 1).ok())
                                .unwrap_or_default()
                        },
                    );
                    language_popup.set_target_action(self, sel!(languageChanged:));
                    language_popup
                        .widthAnchor()
                        .constraintEqualToConstant(250.0)
                        .setActive(true);
                    self.setView(&settings_view(
                        &[SettingsDialogControllerRow::new(
                            &language_popup,
                            Some(&NSTextField::labelWithString(
                                &NSString::from_str(&translation::_g("Language:")),
                                self.mtm(),
                            )),
                            Some(translation::_g("Restart the app to use the new language.")),
                        )],
                        None,
                        self.mtm(),
                    ));
                }
                Err(error) => {
                    ErrorAlert::new(&error, self.mtm()).run(
                        NSApplication::sharedApplication(self.mtm())
                            .mainWindow()
                            .as_deref(),
                    );
                    self.setView(&settings_view(&[], None, self.mtm()));
                }
            }
        }

        #[unsafe(method(languageChanged:))]
        fn on_language_changed(&self, sender: &NSPopUpButton) {
            if let Err(error) = translation::Options::configure(|options| {
                let index = sender.indexOfSelectedItem();
                options.set_language(if index <= 0 {
                    translation::FOLLOW_SYSTEM_LANGUAGE
                } else {
                    usize::try_from(index - 1)
                        .ok()
                        .and_then(|index| translation::available_languages().get(index))
                        .map_or(translation::FOLLOW_SYSTEM_LANGUAGE, String::as_str)
                });
            }) {
                ErrorAlert::new(&error, self.mtm()).run(self.view().window().as_deref());
            }
        }
    }
);

impl TranslationViewController {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(());
        unsafe { msg_send![super(this), init] }
    }
}

use crate::{
    controls::settings::{SettingsDialogControllerRow, settings_view},
    error,
};
use objc2::{MainThreadOnly, define_class, msg_send, rc::Retained, runtime::AnyObject, sel};
use objc2_app_kit::{NSPopUpButton, NSTextField, NSViewController};
use objc2_foundation::{MainThreadMarker, NSLocale, NSObjectProtocol, NSRect, NSString};
use parabolic_core::{config, translation};

define_class!(
    #[unsafe(super = NSViewController)]
    #[thread_kind = MainThreadOnly]
    #[derive(Debug)]
    pub struct TranslationViewController;

    unsafe impl NSObjectProtocol for TranslationViewController {}

    impl TranslationViewController {
        #[unsafe(method(languageChanged:))]
        fn language_changed(&self, sender: &NSPopUpButton) {
            match config::translation_options() {
                Ok(mut options) => {
                    let index = sender.indexOfSelectedItem();
                    options.set_language(if index <= 0 {
                        translation::FOLLOW_SYSTEM_LANGUAGE
                    } else {
                        translation::available_languages()
                            .get((index - 1) as usize)
                            .map(String::as_str)
                            .unwrap_or(translation::FOLLOW_SYSTEM_LANGUAGE)
                    });
                    if let Err(error) = config::set_translation_options(options) {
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
            match config::translation_options() {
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
                                .map(|index| (index + 1) as isize)
                                .unwrap_or(0)
                        },
                    );
                    unsafe { language_popup.setTarget(Some(target)) };
                    unsafe { language_popup.setAction(Some(sel!(languageChanged:))) };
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

impl TranslationViewController {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(());
        unsafe { msg_send![super(this), init] }
    }
}

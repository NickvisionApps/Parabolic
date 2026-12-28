use crate::{
    controls::{
        number_control::NumberControl,
        settings::{SettingsDialogControllerRow, settings_view},
    },
    error,
};
use objc2::{
    DefinedClass, MainThreadOnly, define_class, msg_send,
    rc::Retained,
    runtime::{AnyObject, ProtocolObject},
    sel,
};
use objc2_app_kit::{
    NSButton, NSControlStateValueOff, NSControlStateValueOn, NSControlTextEditingDelegate, NSMenu,
    NSMenuItem, NSPathControl, NSPathControlDelegate, NSPathStyle, NSPopUpButton, NSStackView,
    NSTextField, NSTextFieldDelegate, NSView, NSViewController,
};
use objc2_foundation::{
    MainThreadMarker, NSArray, NSNotification, NSObjectProtocol, NSRect, NSString, NSURL, ns_string,
};
use parabolic_core::{config, cookies, translation};
use std::cell::OnceCell;

#[derive(Debug, Default)]
pub struct Ivars {
    cookies_path_control: OnceCell<Retained<NSPathControl>>,
    speed_limit_control: OnceCell<Retained<NumberControl>>,
}

define_class!(
    #[unsafe(super = NSViewController)]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    #[derive(Debug)]
    pub struct ExtractorTabViewController;

    unsafe impl NSObjectProtocol for ExtractorTabViewController {}

    unsafe impl NSControlTextEditingDelegate for ExtractorTabViewController {
        #[unsafe(method(controlTextDidChange:))]
        fn control_text_did_change(&self, notification: &NSNotification) {
            if let Some(field) = notification
                .object()
                .and_then(|object| object.downcast::<NSTextField>().ok())
            {
                match config::extractor_options() {
                    Ok(mut options) => {
                        options.set_proxy_url(field.stringValue().to_string());
                        if let Err(error) = config::set_extractor_options(options) {
                            error::show_error_alert(error.to_string(), self.mtm());
                        }
                    }
                    Err(error) => {
                        error::show_error_alert(error.to_string(), self.mtm());
                    }
                };
            }
        }
    }

    unsafe impl NSPathControlDelegate for ExtractorTabViewController {
        #[unsafe(method(pathControl:willPopUpMenu:))]
        fn path_control_will_pop_up_menu(&self, _path_control: &NSPathControl, menu: &NSMenu) {
            let item = unsafe {
                NSMenuItem::initWithTitle_action_keyEquivalent(
                    NSMenuItem::alloc(self.mtm()),
                    &NSString::from_str(&translation::_g("Clear")),
                    Some(sel!(clearCookiesFile:)),
                    ns_string!(""),
                )
            };
            unsafe { item.setTarget(Some(self)) };
            menu.addItem(&NSMenuItem::separatorItem(self.mtm()));
            menu.addItem(&item);
        }
    }

    unsafe impl NSTextFieldDelegate for ExtractorTabViewController {}

    impl ExtractorTabViewController {
        #[unsafe(method(clearCookiesFile:))]
        fn clear_cookies_file(&self, _sender: &NSMenuItem) {
            if let Some(path_control) = self.ivars().cookies_path_control.get() {
                path_control.setURL(None);
                unsafe { path_control.sendAction_to(Some(sel!(cookiesFileChanged:)), Some(self)) };
            }
        }

        #[unsafe(method(cookiesBrowserChanged:))]
        fn cookies_browser_changed(&self, sender: &NSPopUpButton) {
            match config::extractor_options() {
                Ok(mut options) => {
                    options.set_cookies_browser(match sender.indexOfSelectedItem() {
                        1 => cookies::Browser::Brave,
                        2 => cookies::Browser::Chrome,
                        3 => cookies::Browser::Chromium,
                        4 => cookies::Browser::Edge,
                        5 => cookies::Browser::Firefox,
                        6 => cookies::Browser::Opera,
                        7 => cookies::Browser::Vivaldi,
                        8 => cookies::Browser::Whale,
                        _ => cookies::Browser::None,
                    });
                    if let Err(error) = config::set_extractor_options(options) {
                        error::show_error_alert(error.to_string(), self.mtm());
                    }
                }
                Err(error) => {
                    error::show_error_alert(error.to_string(), self.mtm());
                }
            };
        }

        #[unsafe(method(cookiesFileChanged:))]
        fn cookies_file_changed(&self, sender: &NSPathControl) {
            match config::extractor_options() {
                Ok(mut options) => {
                    options.set_cookies_path(
                        sender
                            .URL()
                            .and_then(|url| url.path())
                            .map(|path| path.to_string())
                            .unwrap_or_default(),
                    );
                    if let Err(error) = config::set_extractor_options(options) {
                        error::show_error_alert(error.to_string(), self.mtm());
                    }
                }
                Err(error) => {
                    error::show_error_alert(error.to_string(), self.mtm());
                }
            };
        }

        #[unsafe(method(limitDownloadSpeedChanged:))]
        fn limit_download_speed_changed(&self, sender: &NSButton) {
            if let Some(speed_limit_control) = self.ivars().speed_limit_control.get() {
                let enabled = sender.state() == NSControlStateValueOn;
                speed_limit_control.set_enabled(enabled);
                self.save_speed_limit(enabled.then(|| speed_limit_control.value()));
            }
        }

        #[unsafe(method(loadView))]
        fn load_view(&self) {
            let target: &AnyObject = self;
            match config::extractor_options() {
                Ok(options) => {
                    let cookies_browser_popup = NSPopUpButton::initWithFrame_pullsDown(
                        NSPopUpButton::alloc(self.mtm()),
                        NSRect::default(),
                        false,
                    );
                    for browser in [
                        cookies::Browser::None,
                        cookies::Browser::Brave,
                        cookies::Browser::Chrome,
                        cookies::Browser::Chromium,
                        cookies::Browser::Edge,
                        cookies::Browser::Firefox,
                        cookies::Browser::Opera,
                        cookies::Browser::Vivaldi,
                        cookies::Browser::Whale,
                    ] {
                        cookies_browser_popup
                            .addItemWithTitle(&NSString::from_str(&browser.to_string()));
                    }
                    cookies_browser_popup.selectItemAtIndex(match options.cookies_browser() {
                        cookies::Browser::None => 0,
                        cookies::Browser::Brave => 1,
                        cookies::Browser::Chrome => 2,
                        cookies::Browser::Chromium => 3,
                        cookies::Browser::Edge => 4,
                        cookies::Browser::Firefox => 5,
                        cookies::Browser::Opera => 6,
                        cookies::Browser::Vivaldi => 7,
                        cookies::Browser::Whale => 8,
                    });
                    unsafe { cookies_browser_popup.setTarget(Some(target)) };
                    unsafe { cookies_browser_popup.setAction(Some(sel!(cookiesBrowserChanged:))) };
                    cookies_browser_popup
                        .widthAnchor()
                        .constraintEqualToConstant(250.0)
                        .setActive(true);
                    let cookies_path_control = self
                        .ivars()
                        .cookies_path_control
                        .get_or_init(|| NSPathControl::new(self.mtm()));
                    cookies_path_control.setPathStyle(NSPathStyle::PopUp);
                    cookies_path_control.setEditable(true);
                    cookies_path_control
                        .setAllowedTypes(Some(&NSArray::from_slice(&[ns_string!("txt")])));
                    cookies_path_control.setPlaceholderString(Some(&NSString::from_str(
                        &translation::_g("No file selected"),
                    )));
                    if options.cookies_path().is_file() {
                        cookies_path_control.setURL(Some(&NSURL::fileURLWithPath(
                            &NSString::from_str(&options.cookies_path().to_string_lossy()),
                        )));
                    }
                    cookies_path_control.setDelegate(Some(ProtocolObject::from_ref(self)));
                    unsafe { cookies_path_control.setTarget(Some(target)) };
                    unsafe { cookies_path_control.setAction(Some(sel!(cookiesFileChanged:))) };
                    cookies_path_control
                        .widthAnchor()
                        .constraintEqualToConstant(250.0)
                        .setActive(true);
                    let proxy_url_field = NSTextField::textFieldWithString(
                        &NSString::from_str(options.proxy_url()),
                        self.mtm(),
                    );
                    unsafe { proxy_url_field.setDelegate(Some(ProtocolObject::from_ref(self))) };
                    proxy_url_field
                        .widthAnchor()
                        .constraintEqualToConstant(250.0)
                        .setActive(true);
                    let limit_download_speed_checkbox = unsafe {
                        NSButton::checkboxWithTitle_target_action(
                            &NSString::from_str(&translation::_g("Limit Download Speed")),
                            Some(target),
                            Some(sel!(limitDownloadSpeedChanged:)),
                            self.mtm(),
                        )
                    };
                    limit_download_speed_checkbox.setState(if options.speed_limit().is_some() {
                        NSControlStateValueOn
                    } else {
                        NSControlStateValueOff
                    });
                    let speed_limit_control = self.ivars().speed_limit_control.get_or_init(|| {
                        NumberControl::new(
                            options.speed_limit().unwrap_or(1024),
                            512..=10240,
                            512,
                            90.0,
                            self,
                            sel!(speedLimitChanged:),
                            self.mtm(),
                        )
                    });
                    let speed_limit_row = NSStackView::stackViewWithViews(
                        &NSArray::from_slice(&[
                            &limit_download_speed_checkbox as &NSView,
                            speed_limit_control,
                            &NSTextField::labelWithString(
                                &NSString::from_str(&translation::_g("KiB/s")),
                                self.mtm(),
                            ),
                        ]),
                        self.mtm(),
                    );
                    speed_limit_control.set_enabled(options.speed_limit().is_some());
                    let translate_metadata_checkbox = unsafe {
                        NSButton::checkboxWithTitle_target_action(
                            &NSString::from_str(&translation::_g(
                                "Translate Metadata and Chapters",
                            )),
                            Some(target),
                            Some(sel!(translateMetadataChanged:)),
                            self.mtm(),
                        )
                    };
                    translate_metadata_checkbox.setState(
                        if options.translate_metadata_and_chapters() {
                            NSControlStateValueOn
                        } else {
                            NSControlStateValueOff
                        },
                    );
                    let use_part_files_checkbox = unsafe {
                        NSButton::checkboxWithTitle_target_action(
                            &NSString::from_str(&translation::_g("Use Part Files")),
                            Some(target),
                            Some(sel!(usePartFilesChanged:)),
                            self.mtm(),
                        )
                    };
                    use_part_files_checkbox.setState(if options.use_part_files() {
                        NSControlStateValueOn
                    } else {
                        NSControlStateValueOff
                    });
                    let use_sponsorblock_checkbox = unsafe {
                        NSButton::checkboxWithTitle_target_action(
                            &NSString::from_str(&translation::_g("Use SponsorBlock for YouTube")),
                            Some(target),
                            Some(sel!(useSponsorblockChanged:)),
                            self.mtm(),
                        )
                    };
                    use_sponsorblock_checkbox.setState(if options.use_sponsorblock() {
                        NSControlStateValueOn
                    } else {
                        NSControlStateValueOff
                    });
                    self.setView(&settings_view(&[
                        SettingsDialogControllerRow::new(
                            &cookies_browser_popup,
                            Some(&NSTextField::labelWithString(
                                &NSString::from_str(&translation::_g("Cookies from Browser:")),
                                self.mtm(),
                            )),
                            Some(translation::_g(
                                "Use your sign-ins from this browser to reach private or age-restricted media.",
                            )),
                        ),
                        SettingsDialogControllerRow::new(
                            cookies_path_control,
                            Some(&NSTextField::labelWithString(
                                &NSString::from_str(&translation::_g("Cookies File:")),
                                self.mtm(),
                            )),
                            Some(translation::_g(
                                "Use sign-ins from a cookies.txt file. Ignored when a browser is chosen.",
                            )),
                        ),
                        SettingsDialogControllerRow::new(
                            &proxy_url_field,
                            Some(&NSTextField::labelWithString(
                                &NSString::from_str(&translation::_g("Proxy URL:")),
                                self.mtm(),
                            )),
                            Some(translation::_g(
                                "Connect to sites through this proxy server.",
                            )),
                        ),
                        SettingsDialogControllerRow::new(&speed_limit_row, None, None),
                        SettingsDialogControllerRow::new(
                            &translate_metadata_checkbox,
                            None,
                            Some(translation::_g(
                                "Request YouTube titles and chapters in the app's language.",
                            )),
                        ),
                        SettingsDialogControllerRow::new(
                            &use_part_files_checkbox,
                            None,
                            Some(translation::_g(
                                "Keep unfinished downloads in separate .part files.",
                            )),
                        ),
                        SettingsDialogControllerRow::new(
                            &use_sponsorblock_checkbox,
                            None,
                            Some(translation::_g(
                                "Cut sponsors, intros and other extras out of YouTube videos.",
                            )),
                        ),
                    ], self.mtm()))
                }
                Err(error) => {
                    error::show_error_alert(error.to_string(), self.mtm());
                    self.setView(&settings_view(&[], self.mtm()))
                }
            }
        }

        #[unsafe(method(speedLimitChanged:))]
        fn speed_limit_changed(&self, sender: &NumberControl) {
            self.save_speed_limit(Some(sender.value()));
        }

        #[unsafe(method(translateMetadataChanged:))]
        fn translate_metadata_changed(&self, sender: &NSButton) {
            match config::extractor_options() {
                Ok(mut options) => {
                    options.set_translate_metadata_and_chapters(
                        sender.state() == NSControlStateValueOn,
                    );
                    if let Err(error) = config::set_extractor_options(options) {
                        error::show_error_alert(error.to_string(), self.mtm());
                    }
                }
                Err(error) => {
                    error::show_error_alert(error.to_string(), self.mtm());
                }
            };
        }

        #[unsafe(method(usePartFilesChanged:))]
        fn use_part_files_changed(&self, sender: &NSButton) {
            match config::extractor_options() {
                Ok(mut options) => {
                    options.set_use_part_files(sender.state() == NSControlStateValueOn);
                    if let Err(error) = config::set_extractor_options(options) {
                        error::show_error_alert(error.to_string(), self.mtm());
                    }
                }
                Err(error) => {
                    error::show_error_alert(error.to_string(), self.mtm());
                }
            };
        }

        #[unsafe(method(useSponsorblockChanged:))]
        fn use_sponsorblock_changed(&self, sender: &NSButton) {
            match config::extractor_options() {
                Ok(mut options) => {
                    options.set_use_sponsorblock(sender.state() == NSControlStateValueOn);
                    if let Err(error) = config::set_extractor_options(options) {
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

impl ExtractorTabViewController {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Ivars::default());
        unsafe { msg_send![super(this), init] }
    }

    fn save_speed_limit(&self, value: Option<i32>) {
        match config::extractor_options() {
            Ok(mut options) => {
                options.set_speed_limit(value);
                if let Err(error) = config::set_extractor_options(options) {
                    error::show_error_alert(error.to_string(), self.mtm());
                }
            }
            Err(error) => {
                error::show_error_alert(error.to_string(), self.mtm());
            }
        };
    }
}

use crate::controls::{
    error::ErrorAlert,
    settings::{SettingsDialogControllerRow, settings_view},
};
use objc2::{
    DefinedClass, MainThreadOnly, define_class, msg_send,
    rc::Retained,
    runtime::{AnyObject, ProtocolObject},
    sel,
};
use objc2_app_kit::{
    NSControlTextEditingDelegate, NSMenu, NSMenuItem, NSPathControl, NSPathControlDelegate,
    NSPathStyle, NSPopUpButton, NSTextField, NSTextFieldDelegate, NSViewController,
};
use objc2_foundation::{
    MainThreadMarker, NSArray, NSNotification, NSObjectProtocol, NSRect, NSString, NSURL, ns_string,
};
use parabolic_core::{config, cookies, network, translation};
use std::cell::OnceCell;
use strum::VariantArray;

#[derive(Debug, Default)]
pub struct Ivars {
    cookies_path_control: OnceCell<Retained<NSPathControl>>,
}

define_class!(
    #[unsafe(super = NSViewController)]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    #[derive(Debug)]
    pub struct NetworkViewController;

    unsafe impl NSObjectProtocol for NetworkViewController {}

    unsafe impl NSControlTextEditingDelegate for NetworkViewController {
        #[unsafe(method(controlTextDidChange:))]
        fn control_text_did_change(&self, notification: &NSNotification) {
            if let Some(field) = notification
                .object()
                .and_then(|object| object.downcast::<NSTextField>().ok())
                && let Err(error) = config::network_options().and_then(|mut options| {
                    options.set_proxy_url(field.stringValue().to_string());
                    config::set_network_options(options)
                })
            {
                ErrorAlert::new(error.to_string(), self.mtm()).run();
            }
        }
    }

    unsafe impl NSPathControlDelegate for NetworkViewController {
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

    unsafe impl NSTextFieldDelegate for NetworkViewController {}

    impl NetworkViewController {
        #[unsafe(method(clearCookiesFile:))]
        fn clear_cookies_file(&self, _sender: &NSMenuItem) {
            if let Some(path_control) = self.ivars().cookies_path_control.get() {
                path_control.setURL(None);
                unsafe { path_control.sendAction_to(Some(sel!(cookiesFileChanged:)), Some(self)) };
            }
        }

        #[unsafe(method(cookiesBrowserChanged:))]
        fn cookies_browser_changed(&self, sender: &NSPopUpButton) {
            if let Err(error) = config::network_options().and_then(|mut options| {
                options.set_cookies_browser(
                    cookies::Browser::VARIANTS
                        .get(sender.indexOfSelectedItem() as usize)
                        .copied()
                        .unwrap_or(cookies::Browser::None),
                );
                config::set_network_options(options)
            }) {
                ErrorAlert::new(error.to_string(), self.mtm()).run();
            }
        }

        #[unsafe(method(cookiesFileChanged:))]
        fn cookies_file_changed(&self, sender: &NSPathControl) {
            if let Err(error) = config::network_options().and_then(|mut options| {
                options.set_cookies_path(
                    sender
                        .URL()
                        .and_then(|url| url.path())
                        .map(|path| path.to_string())
                        .unwrap_or_default(),
                );
                config::set_network_options(options)
            }) {
                ErrorAlert::new(error.to_string(), self.mtm()).run();
            }
        }

        #[unsafe(method(loadView))]
        fn load_view(&self) {
            let target: &AnyObject = self;
            match config::network_options() {
                Ok(options) => {
                    let proxy_url_field = NSTextField::textFieldWithString(
                        &NSString::from_str(options.proxy_url()),
                        self.mtm(),
                    );
                    proxy_url_field.setPlaceholderString(
                        network::system_proxy_url()
                            .map(|url| NSString::from_str(&url))
                            .as_deref(),
                    );
                    unsafe { proxy_url_field.setDelegate(Some(ProtocolObject::from_ref(self))) };
                    proxy_url_field
                        .widthAnchor()
                        .constraintEqualToConstant(250.0)
                        .setActive(true);
                    let cookies_browser_popup = NSPopUpButton::initWithFrame_pullsDown(
                        NSPopUpButton::alloc(self.mtm()),
                        NSRect::default(),
                        false,
                    );
                    for browser in cookies::Browser::VARIANTS {
                        cookies_browser_popup
                            .addItemWithTitle(&NSString::from_str(&browser.to_string()));
                    }
                    cookies_browser_popup.selectItemAtIndex(
                        cookies::Browser::VARIANTS
                            .iter()
                            .position(|value| *value == options.cookies_browser())
                            .unwrap_or_default() as isize,
                    );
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
                    self.setView(&settings_view(
                        &[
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
                        ],
                        None,
                        self.mtm(),
                    ))
                }
                Err(error) => {
                    ErrorAlert::new(error.to_string(), self.mtm()).run();
                    self.setView(&settings_view(&[], None, self.mtm()))
                }
            }
        }
    }
);

impl NetworkViewController {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Ivars::default());
        unsafe { msg_send![super(this), init] }
    }
}

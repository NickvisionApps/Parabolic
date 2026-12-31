use crate::{
    controls::error::ErrorAlert,
    helpers::traits::NSMenuExt,
    views::{main::MainWindowController, settings::SettingsDialogController},
};
use objc2::{
    AllocAnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send,
    rc::Retained, runtime::AnyObject, sel,
};
use objc2_app_kit::{
    NSAboutPanelOptionCredits, NSAppearance, NSAppearanceNameAqua, NSAppearanceNameDarkAqua,
    NSApplication, NSApplicationDelegate, NSBackspaceCharacter, NSColor, NSEventModifierFlags,
    NSFont, NSFontAttributeName, NSForegroundColorAttributeName, NSMenu, NSMenuItem,
    NSMutableParagraphStyle, NSParagraphStyleAttributeName, NSTextAlignment, NSWorkspace,
};
use objc2_foundation::{
    NSAttributedString, NSDictionary, NSNotification, NSObject, NSObjectProtocol, NSString, NSURL,
    ns_string,
};
use parabolic_core::{
    app,
    config::Configure,
    deno,
    tours::{self, Tour},
    translation, update,
    window::{self, Theme},
    ytdlp,
};
use std::cell::OnceCell;

#[derive(Debug)]
pub struct Ivars {
    main_window: Retained<MainWindowController>,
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
        fn on_did_finish_launching(&self, _notification: &NSNotification) {
            unsafe { self.ivars().main_window.showWindow(None) };
            NSApplication::sharedApplication(self.mtm()).activate();
            match tours::is_completed(Tour::LegalDisclaimer, false) {
                Ok(true) => {}
                Ok(false) => self.ivars().main_window.show_legal_disclaimer(),
                Err(error) => {
                    ErrorAlert::new(&error, self.mtm()).run(
                        NSApplication::sharedApplication(self.mtm())
                            .mainWindow()
                            .as_deref(),
                    );
                }
            }
            match tours::is_completed(Tour::Changelog, true) {
                Ok(true) => {}
                Ok(false) => self.ivars().main_window.show_whats_new(),
                Err(error) => {
                    ErrorAlert::new(&error, self.mtm()).run(
                        NSApplication::sharedApplication(self.mtm())
                            .mainWindow()
                            .as_deref(),
                    );
                }
            }
            match update::Options::load() {
                Ok(options) => {
                    if options.automatically_check_for_updates() {
                        self.ivars().main_window.check_for_updates(false);
                    }
                }
                Err(error) => {
                    ErrorAlert::new(&error, self.mtm()).run(
                        NSApplication::sharedApplication(self.mtm())
                            .mainWindow()
                            .as_deref(),
                    );
                }
            }
        }

        #[unsafe(method(applicationWillFinishLaunching:))]
        fn on_will_finish_launching(&self, _notification: &NSNotification) {
            let app = NSApplication::sharedApplication(self.mtm());
            match window::Options::load() {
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
                    ErrorAlert::new(&error, self.mtm()).run(
                        NSApplication::sharedApplication(self.mtm())
                            .mainWindow()
                            .as_deref(),
                    );
                }
            };
            let main_menu = NSMenu::new(self.mtm());
            let app_menu = main_menu.add_submenu(
                &NSString::from_str(&translation::_p("AppName", "Parabolic")),
                self.mtm(),
            );
            unsafe {
                app_menu.addItemWithTitle_action_keyEquivalent(
                    &NSString::from_str(&translation::_p("AppName", "About Parabolic")),
                    Some(sel!(showAbout:)),
                    ns_string!(""),
                )
            };
            unsafe {
                app_menu.addItemWithTitle_action_keyEquivalent(
                    &NSString::from_str(&translation::_g("Check for Updates…")),
                    Some(sel!(checkForUpdates:)),
                    ns_string!(""),
                )
            };
            app_menu.addItem(&NSMenuItem::separatorItem(self.mtm()));
            unsafe {
                app_menu.addItemWithTitle_action_keyEquivalent(
                    &NSString::from_str(&translation::_g("Settings…")),
                    Some(sel!(showSettings:)),
                    ns_string!(","),
                )
            };
            app_menu.addItem(&NSMenuItem::separatorItem(self.mtm()));
            let services_menu = app_menu.add_submenu(
                &NSString::from_str(&translation::_g("Services")),
                self.mtm(),
            );
            app.setServicesMenu(Some(&services_menu));
            app_menu.addItem(&NSMenuItem::separatorItem(self.mtm()));
            unsafe {
                app_menu.addItemWithTitle_action_keyEquivalent(
                    &NSString::from_str(&translation::_p("AppName", "Hide Parabolic")),
                    Some(sel!(hide:)),
                    ns_string!("h"),
                )
            };
            unsafe {
                app_menu
                    .addItemWithTitle_action_keyEquivalent(
                        &NSString::from_str(&translation::_g("Hide Others")),
                        Some(sel!(hideOtherApplications:)),
                        ns_string!("h"),
                    )
                    .setKeyEquivalentModifierMask(
                        NSEventModifierFlags::Command | NSEventModifierFlags::Option,
                    );
            };
            unsafe {
                app_menu.addItemWithTitle_action_keyEquivalent(
                    &NSString::from_str(&translation::_g("Show All")),
                    Some(sel!(unhideAllApplications:)),
                    ns_string!(""),
                )
            };
            app_menu.addItem(&NSMenuItem::separatorItem(self.mtm()));
            unsafe {
                app_menu.addItemWithTitle_action_keyEquivalent(
                    &NSString::from_str(&translation::_p("AppName", "Quit Parabolic")),
                    Some(sel!(terminate:)),
                    ns_string!("q"),
                )
            };
            let file_menu =
                main_menu.add_submenu(&NSString::from_str(&translation::_g("File")), self.mtm());
            unsafe {
                file_menu.addItemWithTitle_action_keyEquivalent(
                    &NSString::from_str(&translation::_g("Close Window")),
                    Some(sel!(performClose:)),
                    ns_string!("w"),
                )
            };
            let edit_menu =
                main_menu.add_submenu(&NSString::from_str(&translation::_g("Edit")), self.mtm());
            unsafe {
                edit_menu.addItemWithTitle_action_keyEquivalent(
                    &NSString::from_str(&translation::_g("Undo")),
                    Some(sel!(undo:)),
                    ns_string!("z"),
                )
            };
            unsafe {
                edit_menu.addItemWithTitle_action_keyEquivalent(
                    &NSString::from_str(&translation::_g("Redo")),
                    Some(sel!(redo:)),
                    ns_string!("Z"),
                )
            };
            edit_menu.addItem(&NSMenuItem::separatorItem(self.mtm()));
            unsafe {
                edit_menu.addItemWithTitle_action_keyEquivalent(
                    &NSString::from_str(&translation::_g("Cut")),
                    Some(sel!(cut:)),
                    ns_string!("x"),
                )
            };
            unsafe {
                edit_menu.addItemWithTitle_action_keyEquivalent(
                    &NSString::from_str(&translation::_g("Copy")),
                    Some(sel!(copy:)),
                    ns_string!("c"),
                )
            };
            unsafe {
                edit_menu.addItemWithTitle_action_keyEquivalent(
                    &NSString::from_str(&translation::_g("Paste")),
                    Some(sel!(paste:)),
                    ns_string!("v"),
                )
            };
            unsafe {
                edit_menu
                    .addItemWithTitle_action_keyEquivalent(
                        &NSString::from_str(&translation::_g("Paste and Match Style")),
                        Some(sel!(pasteAsPlainText:)),
                        ns_string!("V"),
                    )
                    .setKeyEquivalentModifierMask(
                        NSEventModifierFlags::Command
                            | NSEventModifierFlags::Option
                            | NSEventModifierFlags::Shift,
                    );
            };
            unsafe {
                edit_menu
                    .addItemWithTitle_action_keyEquivalent(
                        &NSString::from_str(&translation::_g("Delete")),
                        Some(sel!(delete:)),
                        &NSString::from_str(&char::from(NSBackspaceCharacter as u8).to_string()),
                    )
                    .setKeyEquivalentModifierMask(NSEventModifierFlags::empty());
            };
            unsafe {
                edit_menu.addItemWithTitle_action_keyEquivalent(
                    &NSString::from_str(&translation::_g("Select All")),
                    Some(sel!(selectAll:)),
                    ns_string!("a"),
                )
            };
            let view_menu =
                main_menu.add_submenu(&NSString::from_str(&translation::_g("View")), self.mtm());
            unsafe {
                view_menu.addItemWithTitle_action_keyEquivalent(
                    &NSString::from_str(&translation::_g("Show Toolbar")),
                    Some(sel!(toggleToolbarShown:)),
                    ns_string!(""),
                )
            };
            unsafe {
                view_menu.addItemWithTitle_action_keyEquivalent(
                    &NSString::from_str(&translation::_g("Customize Toolbar…")),
                    Some(sel!(runToolbarCustomizationPalette:)),
                    ns_string!(""),
                )
            };
            view_menu.addItem(&NSMenuItem::separatorItem(self.mtm()));
            unsafe {
                view_menu.addItemWithTitle_action_keyEquivalent(
                    &NSString::from_str(&translation::_g("Show Sidebar")),
                    Some(sel!(toggleSidebar:)),
                    ns_string!(""),
                )
            };
            unsafe {
                view_menu
                    .addItemWithTitle_action_keyEquivalent(
                        &NSString::from_str(&translation::_g("Enter Full Screen")),
                        Some(sel!(toggleFullScreen:)),
                        ns_string!("f"),
                    )
                    .setKeyEquivalentModifierMask(NSEventModifierFlags::Function);
            }
            let tools_menu =
                main_menu.add_submenu(&NSString::from_str(&translation::_g("Tools")), self.mtm());
            unsafe {
                tools_menu.addItemWithTitle_action_keyEquivalent(
                    &NSString::from_str(&translation::_g("Keyring…")),
                    Some(sel!(showKeyring:)),
                    ns_string!("K"),
                )
            };
            if !app::VERSION.pre.is_empty() {
                let developer_menu = main_menu.add_submenu(
                    &NSString::from_str(&translation::_g("Developer")),
                    self.mtm(),
                );
                unsafe {
                    developer_menu.addItemWithTitle_action_keyEquivalent(
                        &NSString::from_str(&translation::_g("Mark Deno as Outdated")),
                        Some(sel!(markDenoOutdated:)),
                        ns_string!(""),
                    )
                };
                unsafe {
                    developer_menu.addItemWithTitle_action_keyEquivalent(
                        &NSString::from_str(&translation::_g("Mark yt-dlp as Outdated")),
                        Some(sel!(markYtdlpOutdated:)),
                        ns_string!(""),
                    )
                };
                unsafe {
                    developer_menu.addItemWithTitle_action_keyEquivalent(
                        &NSString::from_str(&translation::_g("Reset Tours")),
                        Some(sel!(resetTours:)),
                        ns_string!(""),
                    )
                };
            }
            let window_menu =
                main_menu.add_submenu(&NSString::from_str(&translation::_g("Window")), self.mtm());
            unsafe {
                window_menu.addItemWithTitle_action_keyEquivalent(
                    &NSString::from_str(&translation::_g("Minimize")),
                    Some(sel!(performMiniaturize:)),
                    ns_string!("m"),
                )
            };
            unsafe {
                window_menu.addItemWithTitle_action_keyEquivalent(
                    &NSString::from_str(&translation::_g("Zoom")),
                    Some(sel!(performZoom:)),
                    ns_string!(""),
                )
            };
            window_menu.addItem(&NSMenuItem::separatorItem(self.mtm()));
            unsafe {
                window_menu.addItemWithTitle_action_keyEquivalent(
                    &NSString::from_str(&translation::_g("Bring All to Front")),
                    Some(sel!(arrangeInFront:)),
                    ns_string!(""),
                )
            };
            app.setWindowsMenu(Some(&window_menu));
            let help_menu =
                main_menu.add_submenu(&NSString::from_str(&translation::_g("Help")), self.mtm());
            unsafe {
                help_menu.addItemWithTitle_action_keyEquivalent(
                    &NSString::from_str(&translation::_g("What's New?")),
                    Some(sel!(showWhatsNew:)),
                    ns_string!(""),
                )
            };
            unsafe {
                help_menu.addItemWithTitle_action_keyEquivalent(
                    &NSString::from_str(&translation::_g("View Debugging Information")),
                    Some(sel!(showDebuggingInformation:)),
                    ns_string!(""),
                )
            };
            help_menu.addItem(&NSMenuItem::separatorItem(self.mtm()));
            unsafe {
                help_menu.addItemWithTitle_action_keyEquivalent(
                    &NSString::from_str(&translation::_g("GitHub Repository")),
                    Some(sel!(openRepository:)),
                    ns_string!(""),
                )
            };
            unsafe {
                help_menu.addItemWithTitle_action_keyEquivalent(
                    &NSString::from_str(&translation::_g("Report a Bug")),
                    Some(sel!(openIssues:)),
                    ns_string!(""),
                )
            };
            unsafe {
                help_menu.addItemWithTitle_action_keyEquivalent(
                    &NSString::from_str(&translation::_g("Discussions")),
                    Some(sel!(openDiscussions:)),
                    ns_string!(""),
                )
            };
            app.setHelpMenu(Some(&help_menu));
            app.setMainMenu(Some(&main_menu));
        }

        #[unsafe(method(applicationShouldHandleReopen:hasVisibleWindows:))]
        fn should_handle_reopen_has_visible_windows(
            &self,
            _app: &NSApplication,
            has_visible: bool,
        ) -> bool {
            if !has_visible {
                unsafe { self.ivars().main_window.showWindow(None) };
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
    }

    impl AppDelegate {
        #[unsafe(method(checkForUpdates:))]
        fn check_for_updates(&self, _sender: Option<&AnyObject>) {
            unsafe { self.ivars().main_window.showWindow(None) };
            self.ivars().main_window.check_for_updates(true);
        }

        #[unsafe(method(markDenoOutdated:))]
        fn mark_deno_outdated(&self, _sender: Option<&AnyObject>) {
            deno::mark_outdated();
        }

        #[unsafe(method(markYtdlpOutdated:))]
        fn mark_ytdlp_outdated(&self, _sender: Option<&AnyObject>) {
            ytdlp::mark_outdated();
        }

        #[unsafe(method(openDiscussions:))]
        fn open_discussions(&self, _sender: Option<&AnyObject>) {
            if let Some(url) = NSURL::URLWithString(&NSString::from_str(app::DISCUSSIONS_URL)) {
                NSWorkspace::sharedWorkspace().openURL(&url);
            }
        }

        #[unsafe(method(openIssues:))]
        fn open_issues(&self, _sender: Option<&AnyObject>) {
            if let Some(url) = NSURL::URLWithString(&NSString::from_str(app::ISSUES_URL)) {
                NSWorkspace::sharedWorkspace().openURL(&url);
            }
        }

        #[unsafe(method(openRepository:))]
        fn open_repository(&self, _sender: Option<&AnyObject>) {
            if let Some(url) = NSURL::URLWithString(&NSString::from_str(app::REPO_URL)) {
                NSWorkspace::sharedWorkspace().openURL(&url);
            }
        }

        #[unsafe(method(resetTours:))]
        fn reset_tours(&self, _sender: Option<&AnyObject>) {
            if let Err(error) = tours::clear_all() {
                ErrorAlert::new(&error, self.mtm()).run(
                    NSApplication::sharedApplication(self.mtm())
                        .mainWindow()
                        .as_deref(),
                );
            }
        }

        #[unsafe(method(showAbout:))]
        fn show_about(&self, _sender: Option<&AnyObject>) {
            let paragraph_style = NSMutableParagraphStyle::new();
            paragraph_style.setAlignment(NSTextAlignment::Center);
            let credits = unsafe {
                NSAttributedString::initWithString_attributes(
                    NSAttributedString::alloc(),
                    &NSString::from_str(&translation::_g("Download web video and audio")),
                    Some(&NSDictionary::from_slices(
                        &[
                            NSFontAttributeName,
                            NSForegroundColorAttributeName,
                            NSParagraphStyleAttributeName,
                        ],
                        &[
                            &*NSFont::systemFontOfSize(NSFont::smallSystemFontSize()) as &AnyObject,
                            &NSColor::labelColor(),
                            &paragraph_style,
                        ],
                    )),
                )
            };
            let options = NSDictionary::from_slices(
                &[unsafe { NSAboutPanelOptionCredits }],
                &[&*credits as &AnyObject],
            );
            unsafe {
                NSApplication::sharedApplication(self.mtm())
                    .orderFrontStandardAboutPanelWithOptions(&options)
            };
        }

        #[unsafe(method(showDebuggingInformation:))]
        fn show_debugging_information(&self, _sender: Option<&AnyObject>) {
            unsafe { self.ivars().main_window.showWindow(None) };
            self.ivars().main_window.show_debugging_information();
        }

        #[unsafe(method(showKeyring:))]
        fn show_keyring(&self, _sender: Option<&AnyObject>) {
            unsafe { self.ivars().main_window.showWindow(None) };
            self.ivars().main_window.show_keyring();
        }

        #[unsafe(method(showSettings:))]
        fn show_settings(&self, _sender: Option<&AnyObject>) {
            let controller = self
                .ivars()
                .settings_dialog
                .get_or_init(|| SettingsDialogController::new(self.mtm()));
            unsafe { controller.showWindow(None) };
        }

        #[unsafe(method(showWhatsNew:))]
        fn show_whats_new(&self, _sender: Option<&AnyObject>) {
            unsafe { self.ivars().main_window.showWindow(None) };
            self.ivars().main_window.show_whats_new();
        }
    }
);

impl AppDelegate {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        if let Err(error) = translation::use_user_language() {
            ErrorAlert::new(&error, mtm).run(
                NSApplication::sharedApplication(mtm)
                    .mainWindow()
                    .as_deref(),
            );
        }
        let this = Self::alloc(mtm).set_ivars(Ivars {
            main_window: MainWindowController::new(mtm),
            settings_dialog: OnceCell::new(),
        });
        unsafe { msg_send![super(this), init] }
    }
}

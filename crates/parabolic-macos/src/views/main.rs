use crate::{
    controls::{
        error::ErrorAlert, loading::LoadingViewController, markdown::MarkdownViewController,
    },
    views::keyring::KeyringViewController,
};
use block2::RcBlock;
use dispatch2::{DispatchQueue, MainThreadBound};
use num_traits::ToPrimitive;
use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class, msg_send, rc::Retained,
    runtime::ProtocolObject, sel,
};
use objc2_app_kit::{
    NSAlert, NSApplication, NSBackingStoreType, NSButton, NSControlSize, NSModalResponse,
    NSModalResponseOK, NSProgressIndicator, NSProgressIndicatorStyle, NSTitlebarSeparatorStyle,
    NSToolbar, NSToolbarDelegate, NSToolbarDisplayMode, NSToolbarFlexibleSpaceItemIdentifier,
    NSToolbarItem, NSToolbarSpaceItemIdentifier, NSWindow, NSWindowController, NSWindowDelegate,
    NSWindowStyleMask, NSWindowToolbarStyle, NSWorkspace,
};
use objc2_foundation::{
    NSArray, NSObjectProtocol, NSPoint, NSRect, NSSize, NSString, NSURL, ns_string,
};
use parabolic_core::{
    app, debug, keyring, process::CancellationToken, tours::Tour, translation, update,
};
use std::{
    cell::{Cell, RefCell},
    fmt::Write,
    sync::Arc,
    thread,
};

#[derive(Debug, Default)]
pub struct Ivars {
    checking_for_updates: Cell<bool>,
    update: RefCell<Option<update::Release>>,
    update_requested: Cell<bool>,
}

define_class!(
    #[unsafe(super = NSWindowController)]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    #[derive(Debug)]
    pub struct MainWindowController;

    unsafe impl NSObjectProtocol for MainWindowController {}

    unsafe impl NSToolbarDelegate for MainWindowController {
        #[unsafe(method_id(toolbarAllowedItemIdentifiers:))]
        fn allowed_item_identifiers(&self, _toolbar: &NSToolbar) -> Retained<NSArray<NSString>> {
            NSArray::from_slice(&[unsafe { NSToolbarFlexibleSpaceItemIdentifier }, unsafe {
                NSToolbarSpaceItemIdentifier
            }])
        }

        #[unsafe(method_id(toolbarDefaultItemIdentifiers:))]
        fn default_item_identifiers(&self, _toolbar: &NSToolbar) -> Retained<NSArray<NSString>> {
            NSArray::from_slice(&[])
        }

        #[unsafe(method_id(toolbar:itemForItemIdentifier:willBeInsertedIntoToolbar:))]
        fn item_for_item_identifier_will_be_inserted_into_toolbar(
            &self,
            _toolbar: &NSToolbar,
            identifier: &NSString,
            _will_be_inserted: bool,
        ) -> Option<Retained<NSToolbarItem>> {
            (identifier == ns_string!("update") && self.ivars().update_requested.get()).then(|| {
                let item = NSToolbarItem::initWithItemIdentifier(
                    NSToolbarItem::alloc(self.mtm()),
                    identifier,
                );
                item.setLabel(&NSString::from_str(&translation::_g("Update")));
                let spinner = NSProgressIndicator::new(self.mtm());
                spinner.setStyle(NSProgressIndicatorStyle::Spinning);
                spinner.setControlSize(NSControlSize::Small);
                unsafe { spinner.startAnimation(None) };
                item.setToolTip(Some(&NSString::from_str(&translation::_g(
                    "Checking for updates\u{2026}",
                ))));
                item.setView(Some(&spinner));
                item.setBordered(false);
                item
            })
        }
    }

    unsafe impl NSWindowDelegate for MainWindowController {}

    impl MainWindowController {
        #[unsafe(method(downloadUpdate:))]
        fn download_update(&self, sender: &NSButton) {
            if let Some(sheet) = sender.window()
                && let Some(window) = sheet.sheetParent()
                && let Some(release) = self.ivars().update.borrow().clone()
            {
                window.endSheet_returnCode(&sheet, NSModalResponseOK);
                let token = CancellationToken::new();
                let view_controller = LoadingViewController::new(
                    ns_string!("desktopcomputer.and.arrow.down"),
                    if release.component() == update::Component::App {
                        translation::_p("AppName", "Updating Parabolic")
                    } else {
                        translation::_f("Updating {0}", &[&release.component()])
                    },
                    translation::_g("Downloading the new version\u{2026}"),
                    self.mtm(),
                    Some(token.clone()),
                );
                let progress = Arc::new(MainThreadBound::new(view_controller.clone(), self.mtm()));
                let this = self.retain();
                let update = release.clone();
                view_controller.run_blocking(
                    window,
                    {
                        let token = token.clone();
                        move || {
                            app::download_update(
                                &update,
                                &move |value| {
                                    let progress = Arc::clone(&progress);
                                    DispatchQueue::main().exec_async(move || {
                                        if let Some(mtm) = MainThreadMarker::new() {
                                            progress
                                                .get(mtm)
                                                .set_value(value.to_f64().unwrap_or_default());
                                        }
                                    });
                                },
                                &token,
                            )
                        }
                    },
                    move |result, mtm| {
                        this.ivars().update.replace(None);
                        if !token.is_cancelled() {
                            match result {
                                Ok(path) => {
                                    if release.component() == update::Component::App {
                                        if NSURL::from_file_path(&path).is_some_and(|url| {
                                            NSWorkspace::sharedWorkspace().openURL(&url)
                                        }) {
                                            NSApplication::sharedApplication(mtm).terminate(None);
                                        } else {
                                            ErrorAlert::new(
                                                &translation::_g("Unable to open the disk image"),
                                                mtm,
                                            )
                                            .run(this.window().as_deref());
                                        }
                                        return;
                                    }
                                    if let Some(window) = this.window() {
                                        let alert = NSAlert::new(mtm);
                                        alert.setMessageText(&NSString::from_str(
                                            &translation::_f(
                                                "{0} Updated",
                                                &[&release.component()],
                                            ),
                                        ));
                                        alert.setInformativeText(&NSString::from_str(
                                            &translation::_f(
                                                "{0} was updated to {1}.",
                                                &[&release.component(), release.version()],
                                            ),
                                        ));
                                        alert.addButtonWithTitle(&NSString::from_str(
                                            &translation::_g("OK"),
                                        ));
                                        alert.beginSheetModalForWindow_completionHandler(
                                            &window, None,
                                        );
                                    }
                                }
                                Err(error) => {
                                    ErrorAlert::new(&error, mtm).run(this.window().as_deref());
                                }
                            }
                        }
                    },
                );
            }
        }
    }
);

impl MainWindowController {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let window = unsafe {
            NSWindow::initWithContentRect_styleMask_backing_defer(
                NSWindow::alloc(mtm),
                NSRect::new(NSPoint::new(10.0, 10.0), NSSize::new(900.0, 700.0)),
                NSWindowStyleMask::Titled
                    | NSWindowStyleMask::Closable
                    | NSWindowStyleMask::Miniaturizable
                    | NSWindowStyleMask::Resizable
                    | NSWindowStyleMask::FullSizeContentView,
                NSBackingStoreType::Buffered,
                false,
            )
        };
        unsafe { window.setReleasedWhenClosed(false) };
        window.setTitle(&NSString::from_str(&translation::_p(
            "AppName",
            "Parabolic",
        )));
        window.setSubtitle(&NSString::from_str(&if app::VERSION.pre.is_empty() {
            String::new()
        } else {
            translation::_g("Preview")
        }));
        window.setTitlebarAppearsTransparent(true);
        window.setTitlebarSeparatorStyle(NSTitlebarSeparatorStyle::Automatic);
        window.setToolbarStyle(NSWindowToolbarStyle::Unified);
        window.setContentMinSize(NSSize::new(800.0, 600.0));
        window.center();
        let this = Self::alloc(mtm).set_ivars(Ivars::default());
        let this: Retained<Self> = unsafe { msg_send![super(this), initWithWindow: &*window] };
        this.setWindowFrameAutosaveName(ns_string!("MainWindow"));
        window.setDelegate(Some(ProtocolObject::from_ref(&*this)));
        let toolbar =
            NSToolbar::initWithIdentifier(NSToolbar::alloc(mtm), ns_string!("MainToolbar"));
        toolbar.setDelegate(Some(ProtocolObject::from_ref(&*this)));
        toolbar.setDisplayMode(NSToolbarDisplayMode::IconOnly);
        toolbar.setAllowsUserCustomization(true);
        toolbar.setAutosavesConfiguration(true);
        window.setToolbar(Some(&toolbar));
        this
    }

    pub fn check_for_updates(&self, requested: bool) {
        if self.ivars().update.borrow().is_some() {
            return;
        }
        if requested {
            self.ivars().update_requested.set(true);
            if let Some(toolbar) = self.window().and_then(|window| window.toolbar())
                && !toolbar
                    .items()
                    .iter()
                    .any(|item| *item.itemIdentifier() == *ns_string!("update"))
            {
                toolbar.insertItemWithItemIdentifier_atIndex(ns_string!("update"), 0);
            }
        }
        if self.ivars().checking_for_updates.get() {
            return;
        }
        self.ivars().checking_for_updates.set(true);
        let this = MainThreadBound::new(self.retain(), self.mtm());
        thread::spawn(move || {
            let update = app::check_for_updates();
            DispatchQueue::main().exec_async(move || {
                if let Some(mtm) = MainThreadMarker::new() {
                    let this = this.get(mtm);
                    this.ivars().checking_for_updates.set(false);
                    let requested = this.ivars().update_requested.replace(false);
                    if let Some(toolbar) = this.window().and_then(|window| window.toolbar())
                        && let Some(index) = toolbar
                            .items()
                            .iter()
                            .position(|item| *item.itemIdentifier() == *ns_string!("update"))
                    {
                        toolbar.removeItemAtIndex(isize::try_from(index).unwrap_or_default());
                    }
                    match update {
                        Ok(Some(release)) => {
                            if let Some(window) = this.window() {
                                let mut markdown = String::new();
                                if release.component() == update::Component::App {
                                    markdown += &translation::_p(
                                        "AppName",
                                        "Save your work before downloading. When the download finishes, Parabolic will open the disk image and quit. Drag Parabolic to Applications to finish updating.",
                                    );
                                    markdown += "\n\n";
                                }
                                markdown += release.changelog();
                                write!(
                                    markdown,
                                    "\n\n[{}]({})",
                                    translation::_g("View on GitHub"),
                                    release.release_url()
                                )
                                .ok();
                                let mut description =
                                    if release.component() == update::Component::App {
                                        translation::_f("Version {0}", &[release.version()])
                                    } else {
                                        translation::_f(
                                            "A dependency has an update available to version {0}.",
                                            &[release.version()],
                                        )
                                    };
                                if release.is_prerelease() {
                                    description = translation::_f("Preview | {0}", &[&description]);
                                }
                                let view_controller = MarkdownViewController::new(
                                    ns_string!("arrow.down.circle"),
                                    release.component().to_string(),
                                    Some(description),
                                    markdown,
                                    translation::_g("Download"),
                                    true,
                                    false,
                                    mtm,
                                );
                                view_controller.set_action(this, sel!(downloadUpdate:));
                                this.ivars().update.replace(Some(release));
                                let this = this.retain();
                                unsafe { this.showWindow(None) };
                                window.beginSheet_completionHandler(
                                    &NSWindow::windowWithContentViewController(&view_controller),
                                    Some(&RcBlock::new(move |response: NSModalResponse| {
                                        if response != NSModalResponseOK {
                                            this.ivars().update.replace(None);
                                        }
                                    })),
                                );
                            }
                        }
                        Ok(None) => {
                            if requested && let Some(window) = this.window() {
                                let alert = NSAlert::new(mtm);
                                alert.setMessageText(&NSString::from_str(&translation::_g(
                                    "No Update Available",
                                )));
                                alert.setInformativeText(&NSString::from_str(&translation::_p(
                                    "AppName",
                                    "You are running the latest version of Parabolic and its dependencies.",
                                )));
                                alert.addButtonWithTitle(&NSString::from_str(&translation::_g(
                                    "OK",
                                )));
                                alert.beginSheetModalForWindow_completionHandler(&window, None);
                            }
                        }
                        Err(error) => {
                            if requested {
                                ErrorAlert::new(&error, mtm).run(this.window().as_deref());
                            }
                        }
                    }
                }
            });
        });
    }

    pub fn show_debugging_information(&self) {
        if let Some(window) = self.window() {
            LoadingViewController::new(
                ns_string!("apple.terminal"),
                translation::_g("Loading Debugging Information"),
                translation::_g("Scanning your environment\u{2026}"),
                self.mtm(),
                None,
            )
            .run_blocking(window.clone(), debug::report, move |information, mtm| {
                window.beginSheet_completionHandler(
                    &NSWindow::windowWithContentViewController(&MarkdownViewController::new(
                        ns_string!("ladybug"),
                        translation::_g("Debugging Information"),
                        None,
                        information,
                        translation::_g("Done"),
                        false,
                        true,
                        mtm,
                    )),
                    None,
                );
            });
        }
    }

    pub fn show_keyring(&self) {
        if let Some(window) = self.window() {
            LoadingViewController::new(
                ns_string!("key"),
                translation::_g("Loading Keyring"),
                translation::_g("Reading your saved passwords\u{2026}"),
                self.mtm(),
                None,
            )
            .run_blocking(window.clone(), keyring::all, move |credentials, mtm| {
                match credentials {
                    Ok(credentials) => window.beginSheet_completionHandler(
                        &NSWindow::windowWithContentViewController(&KeyringViewController::new(
                            credentials,
                            mtm,
                        )),
                        None,
                    ),
                    Err(error) => ErrorAlert::new(&error, mtm).run(Some(&window)),
                }
            });
        }
    }

    pub fn show_legal_disclaimer(&self) {
        if let Some(window) = self.window() {
            let mtm = self.mtm();
            let parent = window.retain();
            window.beginSheet_completionHandler(
                &NSWindow::windowWithContentViewController(&MarkdownViewController::new(
                    ns_string!("hammer"),
                    translation::_g("Legal Copyright Disclaimer"),
                    None,
                    format!(
                        "{}\n\n{}",
                        translation::_p(
                            "AppName",
                            "Videos on YouTube and other sites may be subject to DMCA protection. The authors of Parabolic do not endorse, and are not responsible for, the use of this application in means that will violate these laws.",
                        ),
                        translation::_f(
                            "Clicking \u{201C}{0}\u{201D} is your acceptance to this disclaimer.",
                            &[&translation::_g("I understand")],
                        ),
                    ),
                    translation::_g("I understand"),
                    false,
                    false,
                    self.mtm(),
                )),
                Some(&RcBlock::new(move |_: NSModalResponse| {
                    if let Err(error) = Tour::LegalDisclaimer.complete() {
                        ErrorAlert::new(&error, mtm).run(Some(&parent));
                    }
                })),
            );
        }
    }

    pub fn show_whats_new(&self) {
        if let Some(window) = self.window() {
            let mtm = self.mtm();
            let parent = window.retain();
            window.beginSheet_completionHandler(
                &NSWindow::windowWithContentViewController(&MarkdownViewController::new(
                    ns_string!("sparkles"),
                    translation::_g("What's New?"),
                    Some(translation::_f("Version {0}", &[&*app::VERSION])),
                    app::CHANGELOG,
                    translation::_g("Done"),
                    false,
                    false,
                    self.mtm(),
                )),
                Some(&RcBlock::new(move |_: NSModalResponse| {
                    if let Err(error) = Tour::Changelog.complete() {
                        ErrorAlert::new(&error, mtm).run(Some(&parent));
                    }
                })),
            );
        }
    }
}

use crate::controls::{
    error::ErrorAlert, loading::LoadingViewController, markdown::MarkdownViewController,
};
use block2::RcBlock;
use dispatch2::{DispatchQueue, MainThreadBound};
use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class, msg_send,
    rc::Retained,
    runtime::{AnyObject, ProtocolObject},
    sel,
};
use objc2_app_kit::{
    NSAlert, NSApplication, NSBackingStoreType, NSButton, NSControlSize, NSImage, NSModalResponse,
    NSProgressIndicator, NSProgressIndicatorStyle, NSTitlebarSeparatorStyle, NSToolbar,
    NSToolbarDelegate, NSToolbarDisplayMode, NSToolbarFlexibleSpaceItemIdentifier, NSToolbarItem,
    NSToolbarSpaceItemIdentifier, NSWindow, NSWindowController, NSWindowDelegate,
    NSWindowStyleMask, NSWindowToolbarStyle, NSWorkspace,
};
use objc2_foundation::{
    NSArray, NSObjectProtocol, NSPoint, NSRect, NSSize, NSString, NSURL, ns_string,
};
use parabolic_core::{
    app,
    process::CancellationToken,
    tours::{self, Tour},
    translation, update,
};
use std::{
    cell::{Cell, RefCell},
    sync::Arc,
    thread,
};

#[derive(Debug, Default)]
pub struct Ivars {
    checking_for_updates: Cell<bool>,
    download_token: RefCell<CancellationToken>,
    update: RefCell<Option<update::Info>>,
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
            NSArray::from_slice(&[
                ns_string!("update"),
                unsafe { NSToolbarFlexibleSpaceItemIdentifier },
                unsafe { NSToolbarSpaceItemIdentifier },
            ])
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
            will_be_inserted: bool,
        ) -> Option<Retained<NSToolbarItem>> {
            if identifier == ns_string!("update") {
                let item = NSToolbarItem::initWithItemIdentifier(
                    NSToolbarItem::alloc(self.mtm()),
                    identifier,
                );
                item.setLabel(&NSString::from_str(&translation::_g("Update")));
                item.setPaletteLabel(&NSString::from_str(&translation::_g("Update")));
                if self.ivars().update_requested.get() {
                    let spinner = NSProgressIndicator::new(self.mtm());
                    spinner.setStyle(NSProgressIndicatorStyle::Spinning);
                    spinner.setControlSize(NSControlSize::Small);
                    unsafe { spinner.startAnimation(None) };
                    item.setToolTip(Some(&NSString::from_str(&translation::_g(
                        "Checking for updates…",
                    ))));
                    item.setView(Some(&spinner));
                    item.setBordered(false);
                    Some(item)
                } else {
                    item.setImage(
                        NSImage::imageWithSystemSymbolName_accessibilityDescription(
                            ns_string!("desktopcomputer.and.arrow.down"),
                            Some(&NSString::from_str(&translation::_g("Update"))),
                        )
                        .as_deref(),
                    );
                    (!will_be_inserted).then_some(item)
                }
            } else {
                None
            }
        }
    }

    unsafe impl NSWindowDelegate for MainWindowController {}

    impl MainWindowController {
        #[unsafe(method(downloadUpdate:))]
        fn download_update(&self, sender: &NSButton) {
            if let Some(sheet) = sender.window()
                && let Some(info) = self.ivars().update.borrow().clone()
            {
                let view_controller = LoadingViewController::new(
                    ns_string!("desktopcomputer.and.arrow.down"),
                    match info.owner() {
                        "denoland" => translation::_f("Updating {0}", &[&"Deno"]),
                        "yt-dlp" => translation::_f("Updating {0}", &[&"yt-dlp"]),
                        _ => translation::_p("AppName", "Updating Parabolic"),
                    },
                    translation::_g("Downloading the new version…"),
                    true,
                    self.mtm(),
                );
                sheet.setContentViewController(Some(&view_controller));
                sheet.setPreventsApplicationTerminationWhenModal(false);
                let token = CancellationToken::new();
                self.ivars().download_token.replace(token.clone());
                let view_controller = Arc::new(MainThreadBound::new(view_controller, self.mtm()));
                let this = MainThreadBound::new(self.retain(), self.mtm());
                thread::spawn(move || {
                    let progress = Arc::clone(&view_controller);
                    let percent = Cell::new(0);
                    let result = app::download_update(
                        &info,
                        &move |downloaded, total| {
                            if let Some(value) = (downloaded * 100).checked_div(total)
                                && value != percent.get()
                            {
                                percent.set(value);
                                let progress = Arc::clone(&progress);
                                DispatchQueue::main().exec_async(move || {
                                    if let Some(mtm) = MainThreadMarker::new() {
                                        progress.get(mtm).set_value(value as f64);
                                    }
                                });
                            }
                        },
                        &token,
                    );
                    DispatchQueue::main().exec_async(move || {
                        if let Some(mtm) = MainThreadMarker::new()
                            && !token.is_cancelled()
                        {
                            if let Some(sheet) = view_controller.get(mtm).view().window()
                                && let Some(parent) = sheet.sheetParent()
                            {
                                parent.endSheet(&sheet);
                            }
                            match result {
                                Ok(path) => {
                                    if info.owner() == app::REPO_OWNER {
                                        if NSURL::from_file_path(&path).is_some_and(|url| {
                                            NSWorkspace::sharedWorkspace().openURL(&url)
                                        }) {
                                            NSApplication::sharedApplication(mtm).terminate(None);
                                        } else {
                                            ErrorAlert::new(
                                                translation::_g("Unable to open the disk image"),
                                                mtm,
                                            )
                                            .run();
                                        }
                                    } else {
                                        let name = if info.owner() == "denoland" {
                                            "Deno"
                                        } else {
                                            "yt-dlp"
                                        };
                                        if let Some(window) = this.get(mtm).window() {
                                            let alert = NSAlert::new(mtm);
                                            alert.setMessageText(&NSString::from_str(
                                                &translation::_f("{0} Updated", &[&name]),
                                            ));
                                            alert.setInformativeText(&NSString::from_str(
                                                &translation::_f(
                                                    "{0} was updated to version {1}.",
                                                    &[&name, info.version()],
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
                                }
                                Err(error) => ErrorAlert::new(error.to_string(), mtm).run(),
                            }
                        }
                    });
                });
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
                        toolbar.removeItemAtIndex(index as isize);
                    }
                    match update {
                        Ok(Some(info)) => this.show_update(info),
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
                                ErrorAlert::new(error.to_string(), mtm).run();
                            }
                        }
                    }
                }
            });
        });
    }

    pub fn show_debugging_information(&self) {
        if let Some(window) = self.window() {
            let loading = NSWindow::windowWithContentViewController(&LoadingViewController::new(
                ns_string!("apple.terminal"),
                translation::_g("Loading Debugging Information"),
                translation::_g("Scanning your environment…"),
                false,
                self.mtm(),
            ));
            window.beginSheet_completionHandler(&loading, None);
            let this = MainThreadBound::new((window, loading), self.mtm());
            thread::spawn(move || {
                let information = app::debugging_information();
                DispatchQueue::main().exec_async(move || {
                    if let Some(mtm) = MainThreadMarker::new() {
                        let (window, loading) = this.get(mtm);
                        window.endSheet(loading);
                        window.beginSheet_completionHandler(
                            &NSWindow::windowWithContentViewController(
                                &MarkdownViewController::new(
                                    ns_string!("ladybug"),
                                    translation::_g("Debugging Information"),
                                    None,
                                    information,
                                    translation::_g("Done"),
                                    false,
                                    true,
                                    mtm,
                                ),
                            ),
                            None,
                        );
                    }
                });
            });
        }
    }

    pub fn show_legal_disclaimer(&self) {
        if let Some(window) = self.window() {
            let mtm = self.mtm();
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
                            "Clicking '{0}' is your acceptance to this disclaimer.",
                            &[&translation::_g("I understand")],
                        ),
                    ),
                    translation::_g("I understand"),
                    false,
                    false,
                    self.mtm(),
                )),
                Some(&RcBlock::new(move |_: NSModalResponse| {
                    if let Err(error) = tours::complete(Tour::LegalDisclaimer) {
                        ErrorAlert::new(error.to_string(), mtm).run();
                    }
                })),
            );
        }
    }

    fn show_update(&self, info: update::Info) {
        if let Some(window) = self.window() {
            let mut markdown = String::new();
            if info.owner() == app::REPO_OWNER {
                markdown += &translation::_p(
                    "AppName",
                    "Save your work before downloading. When the download finishes, Parabolic will open the disk image and quit. Drag Parabolic to Applications to finish updating.",
                );
                markdown += "\n\n";
            }
            markdown += info.changelog();
            markdown += &format!(
                "\n\n[{}](https://github.com/{}/{}/releases/tag/{})",
                translation::_g("View on GitHub"),
                info.owner(),
                info.repository(),
                info.tag()
            );
            let view_controller = MarkdownViewController::new(
                ns_string!("arrow.down.circle"),
                match info.owner() {
                    "denoland" => "Deno".to_owned(),
                    "yt-dlp" => "yt-dlp".to_owned(),
                    _ => translation::_p("AppName", "Parabolic"),
                },
                Some(
                    match (info.is_prerelease(), info.owner() == app::REPO_OWNER) {
                        (false, false) => translation::_f(
                            "A dependency has an update available to version {0}.",
                            &[info.version()],
                        ),
                        (false, true) => translation::_f("Version {0}", &[info.version()]),
                        (true, false) => translation::_f(
                            "Preview | {0}",
                            &[&translation::_f(
                                "A dependency has an update available to version {0}.",
                                &[info.version()],
                            )],
                        ),
                        (true, true) => translation::_f(
                            "Preview | {0}",
                            &[&translation::_f("Version {0}", &[info.version()])],
                        ),
                    },
                ),
                markdown,
                translation::_g("Download"),
                true,
                false,
                self.mtm(),
            );
            let target: &AnyObject = self;
            view_controller.set_action(target, sel!(downloadUpdate:));
            self.ivars().update.replace(Some(info));
            let this = self.retain();
            unsafe { self.showWindow(None) };
            window.beginSheet_completionHandler(
                &NSWindow::windowWithContentViewController(&view_controller),
                Some(&RcBlock::new(move |_: NSModalResponse| {
                    this.ivars().download_token.borrow().cancel();
                    this.ivars().update.replace(None);
                })),
            );
        }
    }

    pub fn show_whats_new(&self) {
        if let Some(window) = self.window() {
            let mtm = self.mtm();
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
                    if let Err(error) = tours::complete(Tour::Changelog) {
                        ErrorAlert::new(error.to_string(), mtm).run();
                    }
                })),
            );
        }
    }
}

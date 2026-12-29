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
    NSBackingStoreType, NSImage, NSModalResponse, NSTitlebarSeparatorStyle, NSToolbar,
    NSToolbarDelegate, NSToolbarDisplayMode, NSToolbarFlexibleSpaceItemIdentifier, NSToolbarItem,
    NSToolbarSpaceItemIdentifier, NSWindow, NSWindowController, NSWindowDelegate,
    NSWindowStyleMask, NSWindowToolbarStyle,
};
use objc2_foundation::{NSArray, NSObjectProtocol, NSPoint, NSRect, NSSize, NSString, ns_string};
use parabolic_core::{
    app,
    tours::{self, Tour},
    translation,
};
use std::{cell::Cell, thread};

#[derive(Debug, Default)]
pub struct Ivars {
    checking_for_updates: Cell<bool>,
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
                ns_string!("addDownload"),
                unsafe { NSToolbarFlexibleSpaceItemIdentifier },
                unsafe { NSToolbarSpaceItemIdentifier },
            ])
        }

        #[unsafe(method_id(toolbarDefaultItemIdentifiers:))]
        fn default_item_identifiers(&self, _toolbar: &NSToolbar) -> Retained<NSArray<NSString>> {
            NSArray::from_slice(&[ns_string!("addDownload")])
        }

        #[unsafe(method_id(toolbar:itemForItemIdentifier:willBeInsertedIntoToolbar:))]
        fn item_for_item_identifier_will_be_inserted_into_toolbar(
            &self,
            _toolbar: &NSToolbar,
            identifier: &NSString,
            _will_be_inserted: bool,
        ) -> Option<Retained<NSToolbarItem>> {
            if identifier == ns_string!("addDownload") {
                let item = NSToolbarItem::initWithItemIdentifier(
                    NSToolbarItem::alloc(self.mtm()),
                    identifier,
                );
                item.setLabel(&NSString::from_str(&translation::_g("Add")));
                item.setToolTip(Some(&NSString::from_str(&translation::_g("Add Download"))));
                item.setPaletteLabel(&NSString::from_str(&translation::_g("Add Download")));
                item.setImage(
                    NSImage::imageWithSystemSymbolName_accessibilityDescription(
                        ns_string!("plus"),
                        Some(&NSString::from_str(&translation::_g("Add Download"))),
                    )
                    .as_deref(),
                );
                item.setBordered(true);
                let target: &AnyObject = self;
                unsafe { item.setTarget(Some(target)) }
                unsafe { item.setAction(Some(sel!(addDownload:))) }
                Some(item)
            } else {
                None
            }
        }
    }

    unsafe impl NSWindowDelegate for MainWindowController {}

    impl MainWindowController {
        #[unsafe(method(addDownload:))]
        fn add_download(&self, _sender: Option<&AnyObject>) {
            //TODO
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

    pub fn check_for_updates(&self) {
        if self.ivars().checking_for_updates.get() {
            return;
        }
        self.ivars().checking_for_updates.set(true);
        if let Some(window) = self.window() {
            window.setSubtitle(&NSString::from_str(&if app::VERSION.pre.is_empty() {
                translation::_g("Checking for updates...")
            } else {
                translation::_f(
                    "Preview | {0}",
                    &[&translation::_g("Checking for updates...")],
                )
            }));
        }
        let this = MainThreadBound::new(self.retain(), self.mtm());
        thread::spawn(move || {
            let update = app::check_for_updates();
            DispatchQueue::main().exec_async(move || {
                if let Some(mtm) = MainThreadMarker::new() {
                    let this = this.get(mtm);
                    this.ivars().checking_for_updates.set(false);
                    if let Some(window) = this.window() {
                        window.setSubtitle(&NSString::from_str(&if app::VERSION.pre.is_empty() {
                            String::new()
                        } else {
                            translation::_g("Preview")
                        }));
                    }
                    match update {
                        Ok(_) => {
                            //TODO
                        }
                        Err(error) => ErrorAlert::new(error.to_string(), mtm).run(),
                    }
                }
            });
        });
    }

    pub fn show_debugging_information(&self) {
        if let Some(window) = self.window()
            && window.attachedSheet().is_none()
        {
            let loading = NSWindow::windowWithContentViewController(&LoadingViewController::new(
                translation::_g("Loading debugging information..."),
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
                                    translation::_f("Version {0}", &[&*app::VERSION]),
                                    information,
                                    translation::_g("Done"),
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
        if let Some(window) = self.window()
            && window.attachedSheet().is_none()
        {
            let mtm = self.mtm();
            window.beginSheet_completionHandler(
                &NSWindow::windowWithContentViewController(&MarkdownViewController::new(
                    ns_string!("hammer"),
                    translation::_g("Legal Copyright Disclaimer"),
                    "",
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
                    true,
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

    pub fn show_whats_new(&self) {
        if let Some(window) = self.window() {
            let mtm = self.mtm();
            window.beginSheet_completionHandler(
                &NSWindow::windowWithContentViewController(&MarkdownViewController::new(
                    ns_string!("sparkles"),
                    translation::_g("What's New?"),
                    translation::_f("Version {0}", &[&*app::VERSION]),
                    app::CHANGELOG,
                    translation::_g("OK"),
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

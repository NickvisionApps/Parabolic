pub mod aria2;
pub mod discovery;
pub mod download;
pub mod history;
pub mod language;
pub mod network;
pub mod postprocessing;
pub mod update;
pub mod window;

use crate::views::settings::{
    aria2::Aria2ViewController, discovery::DiscoveryViewController,
    download::DownloadViewController, history::HistoryViewController,
    language::TranslationViewController, network::NetworkViewController,
    postprocessing::PostprocessingViewController, update::UpdateViewController,
    window::WindowViewController,
};
use objc2::{
    DefinedClass, MainThreadOnly, define_class, msg_send, rc::Retained, runtime::ProtocolObject,
    sel,
};
use objc2_app_kit::{
    NSBackingStoreType, NSImage, NSToolbar, NSToolbarDelegate, NSToolbarItem, NSView,
    NSViewController, NSWindow, NSWindowController, NSWindowDelegate, NSWindowStyleMask,
    NSWindowToolbarStyle,
};
use objc2_foundation::{
    MainThreadMarker, NSArray, NSObjectProtocol, NSPoint, NSRect, NSSize, NSString, ns_string,
};
use parabolic_core::translation;
use std::cell::OnceCell;

#[derive(Debug, Default)]
pub struct Ivars {
    aria2: OnceCell<Retained<Aria2ViewController>>,
    discovery: OnceCell<Retained<DiscoveryViewController>>,
    download: OnceCell<Retained<DownloadViewController>>,
    history: OnceCell<Retained<HistoryViewController>>,
    network: OnceCell<Retained<NetworkViewController>>,
    postprocessing: OnceCell<Retained<PostprocessingViewController>>,
    translation: OnceCell<Retained<TranslationViewController>>,
    update: OnceCell<Retained<UpdateViewController>>,
    window: OnceCell<Retained<WindowViewController>>,
}

define_class!(
    #[unsafe(super = NSWindowController)]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    #[derive(Debug)]
    pub struct SettingsDialogController;

    unsafe impl NSObjectProtocol for SettingsDialogController {}

    unsafe impl NSToolbarDelegate for SettingsDialogController {
        #[unsafe(method_id(toolbarAllowedItemIdentifiers:))]
        fn allowed_item_identifiers(&self, _toolbar: &NSToolbar) -> Retained<NSArray<NSString>> {
            NSArray::from_slice(&[
                ns_string!("window"),
                ns_string!("translation"),
                ns_string!("discovery"),
                ns_string!("download"),
                ns_string!("postprocessing"),
                ns_string!("history"),
                ns_string!("network"),
                ns_string!("aria2"),
                ns_string!("update"),
            ])
        }

        #[unsafe(method_id(toolbarDefaultItemIdentifiers:))]
        fn default_item_identifiers(&self, _toolbar: &NSToolbar) -> Retained<NSArray<NSString>> {
            NSArray::from_slice(&[
                ns_string!("window"),
                ns_string!("translation"),
                ns_string!("discovery"),
                ns_string!("download"),
                ns_string!("postprocessing"),
                ns_string!("history"),
                ns_string!("network"),
                ns_string!("aria2"),
                ns_string!("update"),
            ])
        }

        #[unsafe(method_id(toolbar:itemForItemIdentifier:willBeInsertedIntoToolbar:))]
        fn item_for_item_identifier_will_be_inserted_into_toolbar(
            &self,
            _toolbar: &NSToolbar,
            identifier: &NSString,
            _will_be_inserted: bool,
        ) -> Option<Retained<NSToolbarItem>> {
            let details = if identifier == ns_string!("aria2") {
                Some((
                    translation::_g("aria2"),
                    ns_string!("apple.terminal.on.rectangle"),
                ))
            } else if identifier == ns_string!("discovery") {
                Some((translation::_g("Discovery"), ns_string!("magnifyingglass")))
            } else if identifier == ns_string!("download") {
                Some((
                    translation::_g("Downloads"),
                    ns_string!("square.and.arrow.down"),
                ))
            } else if identifier == ns_string!("history") {
                Some((translation::_g("History"), ns_string!("clock")))
            } else if identifier == ns_string!("network") {
                Some((translation::_g("Network"), ns_string!("globe")))
            } else if identifier == ns_string!("postprocessing") {
                Some((
                    translation::_g("Postprocessing"),
                    ns_string!("wrench.and.screwdriver"),
                ))
            } else if identifier == ns_string!("translation") {
                Some((translation::_g("Language"), ns_string!("translate")))
            } else if identifier == ns_string!("update") {
                Some((
                    translation::_g("Updates"),
                    ns_string!("arrow.trianglehead.2.clockwise.rotate.90"),
                ))
            } else if identifier == ns_string!("window") {
                Some((translation::_g("Window"), ns_string!("interface.window")))
            } else {
                None
            };
            details.map(|(label, symbol)| {
                let item = NSToolbarItem::initWithItemIdentifier(
                    NSToolbarItem::alloc(self.mtm()),
                    identifier,
                );
                item.setLabel(&NSString::from_str(&label));
                item.setImage(
                    NSImage::imageWithSystemSymbolName_accessibilityDescription(
                        symbol,
                        Some(&NSString::from_str(&label)),
                    )
                    .as_deref(),
                );
                unsafe { item.setTarget(Some(self)) };
                unsafe { item.setAction(Some(sel!(selectTab:))) };
                item
            })
        }

        #[unsafe(method_id(toolbarSelectableItemIdentifiers:))]
        fn selectable_item_identifiers(&self, _toolbar: &NSToolbar) -> Retained<NSArray<NSString>> {
            NSArray::from_slice(&[
                ns_string!("window"),
                ns_string!("translation"),
                ns_string!("discovery"),
                ns_string!("download"),
                ns_string!("postprocessing"),
                ns_string!("history"),
                ns_string!("network"),
                ns_string!("aria2"),
                ns_string!("update"),
            ])
        }
    }

    unsafe impl NSWindowDelegate for SettingsDialogController {}

    impl SettingsDialogController {
        #[unsafe(method(selectTab:))]
        fn select_tab(&self, sender: &NSToolbarItem) {
            let Some(window) = self.window() else {
                return;
            };
            let identifier = sender.itemIdentifier();
            let view_controller: &NSViewController = if *identifier == *ns_string!("aria2") {
                self.ivars()
                    .aria2
                    .get_or_init(|| Aria2ViewController::new(self.mtm()))
            } else if *identifier == *ns_string!("discovery") {
                self.ivars()
                    .discovery
                    .get_or_init(|| DiscoveryViewController::new(self.mtm()))
            } else if *identifier == *ns_string!("download") {
                self.ivars()
                    .download
                    .get_or_init(|| DownloadViewController::new(self.mtm()))
            } else if *identifier == *ns_string!("history") {
                self.ivars()
                    .history
                    .get_or_init(|| HistoryViewController::new(self.mtm()))
            } else if *identifier == *ns_string!("network") {
                self.ivars()
                    .network
                    .get_or_init(|| NetworkViewController::new(self.mtm()))
            } else if *identifier == *ns_string!("postprocessing") {
                self.ivars()
                    .postprocessing
                    .get_or_init(|| PostprocessingViewController::new(self.mtm()))
            } else if *identifier == *ns_string!("translation") {
                self.ivars()
                    .translation
                    .get_or_init(|| TranslationViewController::new(self.mtm()))
            } else if *identifier == *ns_string!("update") {
                self.ivars()
                    .update
                    .get_or_init(|| UpdateViewController::new(self.mtm()))
            } else if *identifier == *ns_string!("window") {
                self.ivars()
                    .window
                    .get_or_init(|| WindowViewController::new(self.mtm()))
            } else {
                return;
            };
            let frame = window.frame();
            let view = view_controller.view();
            let content_size = NSSize::new(
                window.contentRectForFrameRect(frame).size.width,
                view.fittingSize()
                    .height
                    .max(window.contentMinSize().height),
            );
            let height = window
                .frameRectForContentRect(NSRect::new(NSPoint::new(0.0, 0.0), content_size))
                .size
                .height;
            window.setTitle(&sender.label());
            window.setContentView(Some(&NSView::new(self.mtm())));
            window.setFrame_display_animate(
                NSRect::new(
                    NSPoint::new(frame.origin.x, frame.origin.y + frame.size.height - height),
                    NSSize::new(frame.size.width, height),
                ),
                true,
                true,
            );
            view.setFrameSize(content_size);
            window.setContentViewController(Some(view_controller));
        }
    }
);

impl SettingsDialogController {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let window = unsafe {
            NSWindow::initWithContentRect_styleMask_backing_defer(
                NSWindow::alloc(mtm),
                NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(700.0, 150.0)),
                NSWindowStyleMask::Titled
                    | NSWindowStyleMask::Closable
                    | NSWindowStyleMask::Resizable,
                NSBackingStoreType::Buffered,
                false,
            )
        };
        unsafe { window.setReleasedWhenClosed(false) };
        window.setTitle(&NSString::from_str(&translation::_g("Window")));
        window.setToolbarStyle(NSWindowToolbarStyle::Preference);
        window.setContentMinSize(NSSize::new(700.0, 150.0));
        window.center();
        let this = Self::alloc(mtm).set_ivars(Ivars::default());
        let this: Retained<Self> = unsafe { msg_send![super(this), initWithWindow: &*window] };
        window.setDelegate(Some(ProtocolObject::from_ref(&*this)));
        let toolbar =
            NSToolbar::initWithIdentifier(NSToolbar::alloc(mtm), ns_string!("SettingsToolbar"));
        toolbar.setDelegate(Some(ProtocolObject::from_ref(&*this)));
        toolbar.setSelectedItemIdentifier(Some(ns_string!("window")));
        window.setToolbar(Some(&toolbar));
        let window_view_controller = this
            .ivars()
            .window
            .get_or_init(|| WindowViewController::new(mtm));
        window.setContentViewController(Some(window_view_controller));
        this
    }
}

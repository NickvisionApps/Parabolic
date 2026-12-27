use objc2::{
    MainThreadMarker, MainThreadOnly, define_class, msg_send,
    rc::Retained,
    runtime::{AnyObject, ProtocolObject},
    sel,
};
use objc2_app_kit::{
    NSBackingStoreType, NSImage, NSToolbar, NSToolbarDelegate, NSToolbarItem, NSWindow,
    NSWindowController, NSWindowDelegate, NSWindowStyleMask, NSWindowToolbarStyle,
};
use objc2_foundation::{NSArray, NSObjectProtocol, NSPoint, NSRect, NSSize, NSString, ns_string};
use parabolic_core::translation;

define_class!(
    #[unsafe(super = NSWindowController)]
    #[thread_kind = MainThreadOnly]
    pub struct SettingsDialogController;

    unsafe impl NSObjectProtocol for SettingsDialogController {}

    unsafe impl NSWindowDelegate for SettingsDialogController {}

    unsafe impl NSToolbarDelegate for SettingsDialogController {
        #[unsafe(method_id(toolbar:itemForItemIdentifier:willBeInsertedIntoToolbar:))]
        fn item_for_item_identifier_will_be_inserted_into_toolbar(
            &self,
            _toolbar: &NSToolbar,
            identifier: &NSString,
            _will_be_inserted: bool
        ) -> Option<Retained<NSToolbarItem>> {
            let target: &AnyObject = self;
            let item = if identifier == ns_string!("window") {
                let item = NSToolbarItem::initWithItemIdentifier(NSToolbarItem::alloc(self.mtm()), identifier);
                item.setLabel(&NSString::from_str(&translation::_g("Window")));
                item.setImage(
                    NSImage::imageWithSystemSymbolName_accessibilityDescription(
                        ns_string!("interface.window"),
                        Some(&NSString::from_str(&translation::_g("Window"))),
                    ).as_deref()
                );
                Some(item)
            } else if identifier == ns_string!("translation") {
                let item = NSToolbarItem::initWithItemIdentifier(NSToolbarItem::alloc(self.mtm()), identifier);
                item.setLabel(&NSString::from_str(&translation::_g("Translation")));
                item.setImage(
                    NSImage::imageWithSystemSymbolName_accessibilityDescription(
                        ns_string!("translate"),
                        Some(&NSString::from_str(&translation::_g("Translation"))),
                    ).as_deref()
                );
                Some(item)
            } else if identifier == ns_string!("discovery") {
                let item = NSToolbarItem::initWithItemIdentifier(NSToolbarItem::alloc(self.mtm()), identifier);
                item.setLabel(&NSString::from_str(&translation::_g("Discovery")));
                item.setImage(
                    NSImage::imageWithSystemSymbolName_accessibilityDescription(
                        ns_string!("magnifyingglass"),
                        Some(&NSString::from_str(&translation::_g("Discovery"))),
                    ).as_deref()
                );
                Some(item)
            } else if identifier == ns_string!("downloads") {
                let item = NSToolbarItem::initWithItemIdentifier(NSToolbarItem::alloc(self.mtm()), identifier);
                item.setLabel(&NSString::from_str(&translation::_g("Downloads")));
                item.setImage(
                    NSImage::imageWithSystemSymbolName_accessibilityDescription(
                        ns_string!("square.and.arrow.down"),
                        Some(&NSString::from_str(&translation::_g("Downloads"))),
                    ).as_deref()
                );
                Some(item)
            } else if identifier == ns_string!("extractor") {
                let item = NSToolbarItem::initWithItemIdentifier(NSToolbarItem::alloc(self.mtm()), identifier);
                item.setLabel(&NSString::from_str(&translation::_g("Extractor")));
                item.setImage(
                    NSImage::imageWithSystemSymbolName_accessibilityDescription(
                        ns_string!("puzzlepiece.extension"),
                        Some(&NSString::from_str(&translation::_g("Extractor"))),
                    ).as_deref()
                );
                Some(item)
            } else if identifier == ns_string!("aria2") {
                let item = NSToolbarItem::initWithItemIdentifier(NSToolbarItem::alloc(self.mtm()), identifier);
                item.setLabel(&NSString::from_str(&translation::_g("aria2")));
                item.setImage(
                    NSImage::imageWithSystemSymbolName_accessibilityDescription(
                        ns_string!("apple.terminal.on.rectangle"),
                        Some(&NSString::from_str(&translation::_g("aria2"))),
                    ).as_deref()
                );
                Some(item)
            } else if identifier == ns_string!("postprocessing") {
                let item = NSToolbarItem::initWithItemIdentifier(NSToolbarItem::alloc(self.mtm()), identifier);
                item.setLabel(&NSString::from_str(&translation::_g("Postprocessing")));
                item.setImage(
                    NSImage::imageWithSystemSymbolName_accessibilityDescription(
                        ns_string!("wrench.and.screwdriver"),
                        Some(&NSString::from_str(&translation::_g("Postprocessing"))),
                    ).as_deref()
                );
                Some(item)
            } else if identifier == ns_string!("history") {
                let item = NSToolbarItem::initWithItemIdentifier(NSToolbarItem::alloc(self.mtm()), identifier);
                item.setLabel(&NSString::from_str(&translation::_g("History")));
                item.setImage(
                    NSImage::imageWithSystemSymbolName_accessibilityDescription(
                        ns_string!("clock"),
                        Some(&NSString::from_str(&translation::_g("History"))),
                    ).as_deref()
                );
                Some(item)
            } else if identifier == ns_string!("updates") {
                let item = NSToolbarItem::initWithItemIdentifier(NSToolbarItem::alloc(self.mtm()), identifier);
                item.setLabel(&NSString::from_str(&translation::_g("Updates")));
                item.setImage(
                    NSImage::imageWithSystemSymbolName_accessibilityDescription(
                        ns_string!("arrow.trianglehead.2.clockwise.rotate.90"),
                        Some(&NSString::from_str(&translation::_g("Updates"))),
                    ).as_deref()
                );
                Some(item)
            } else {
                None
            };
            if let Some(item) = &item {
                unsafe { item.setTarget(Some(target)) };
                unsafe { item.setAction(Some(sel!(selectTab:))) };
            }
            item
        }

        #[unsafe(method_id(toolbarDefaultItemIdentifiers:))]
        fn default_item_identifiers(&self, _toolbar: &NSToolbar) -> Retained<NSArray<NSString>> {
            NSArray::from_slice(&[
                ns_string!("window"),
                ns_string!("translation"),
                ns_string!("discovery"),
                ns_string!("downloads"),
                ns_string!("extractor"),
                ns_string!("aria2"),
                ns_string!("postprocessing"),
                ns_string!("history"),
                ns_string!("updates")
            ])
        }

        #[unsafe(method_id(toolbarAllowedItemIdentifiers:))]
        fn allowed_item_identifiers(&self, _toolbar: &NSToolbar) -> Retained<NSArray<NSString>> {
            NSArray::from_slice(&[
                ns_string!("window"),
                ns_string!("translation"),
                ns_string!("discovery"),
                ns_string!("downloads"),
                ns_string!("extractor"),
                ns_string!("aria2"),
                ns_string!("postprocessing"),
                ns_string!("history"),
                ns_string!("updates")
            ])
        }

        #[unsafe(method_id(toolbarSelectableItemIdentifiers:))]
        fn selectable_item_identifiers(&self, _toolbar: &NSToolbar) -> Retained<NSArray<NSString>> {
            NSArray::from_slice(&[
                ns_string!("window"),
                ns_string!("translation"),
                ns_string!("discovery"),
                ns_string!("downloads"),
                ns_string!("extractor"),
                ns_string!("aria2"),
                ns_string!("postprocessing"),
                ns_string!("history"),
                ns_string!("updates")
            ])
        }
    }

    impl SettingsDialogController {
        #[unsafe(method(selectTab:))]
        fn select_tab(&self, sender: &NSToolbarItem) {
            if let Some(window) = self.window() {
                window.setTitle(&sender.label());
            }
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
        window.center();
        let this = Self::alloc(mtm).set_ivars(());
        let this: Retained<Self> = unsafe { msg_send![super(this), initWithWindow: &*window] };
        window.setDelegate(Some(ProtocolObject::from_ref(&*this)));
        let toolbar =
            NSToolbar::initWithIdentifier(NSToolbar::alloc(mtm), ns_string!("SettingsToolbar"));
        toolbar.setDelegate(Some(ProtocolObject::from_ref(&*this)));
        toolbar.setSelectedItemIdentifier(Some(ns_string!("window")));
        window.setToolbar(Some(&toolbar));
        this
    }
}

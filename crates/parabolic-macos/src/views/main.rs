use objc2::{
    MainThreadMarker, MainThreadOnly, define_class, msg_send,
    rc::Retained,
    runtime::{AnyObject, ProtocolObject},
    sel,
};
use objc2_app_kit::{
    NSBackingStoreType, NSImage, NSTitlebarSeparatorStyle, NSToolbar, NSToolbarDelegate,
    NSToolbarDisplayMode, NSToolbarFlexibleSpaceItemIdentifier, NSToolbarItem,
    NSToolbarSpaceItemIdentifier, NSWindow, NSWindowController, NSWindowDelegate,
    NSWindowStyleMask, NSWindowToolbarStyle,
};
use objc2_foundation::{NSArray, NSObjectProtocol, NSPoint, NSRect, NSSize, NSString, ns_string};
use parabolic_core::translation;

define_class!(
    #[unsafe(super = NSWindowController)]
    #[thread_kind = MainThreadOnly]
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
        window.setTitlebarAppearsTransparent(true);
        window.setTitlebarSeparatorStyle(NSTitlebarSeparatorStyle::Automatic);
        window.setToolbarStyle(NSWindowToolbarStyle::Unified);
        window.setContentMinSize(NSSize::new(800.0, 600.0));
        window.center();
        let this = Self::alloc(mtm).set_ivars(());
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
}

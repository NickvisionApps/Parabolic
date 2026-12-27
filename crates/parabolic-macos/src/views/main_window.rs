use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send, rc::Retained};
use objc2_app_kit::{NSBackingStoreType, NSWindow, NSWindowController, NSWindowStyleMask};
use objc2_foundation::{NSObjectProtocol, NSPoint, NSRect, NSSize, NSString, ns_string};
use parabolic_core::translation;

define_class!(
    #[unsafe(super = NSWindowController)]
    #[thread_kind = MainThreadOnly]
    pub struct MainWindowController;

    unsafe impl NSObjectProtocol for MainWindowController {}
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
                    | NSWindowStyleMask::Resizable,
                NSBackingStoreType::Buffered,
                false,
            )
        };
        unsafe { window.setReleasedWhenClosed(false) };
        window.setTitle(&NSString::from_str(&translation::_p(
            "AppName",
            "Parabolic",
        )));
        window.setContentMinSize(NSSize::new(800.0, 600.0));
        window.center();
        let this = Self::alloc(mtm).set_ivars(());
        let this: Retained<Self> = unsafe { msg_send![super(this), initWithWindow: &*window] };
        this.setWindowFrameAutosaveName(ns_string!("MainWindow"));
        this
    }
}

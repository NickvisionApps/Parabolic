use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, rc::Retained};
use objc2_app_kit::{
    NSColor, NSFont, NSProgressIndicator, NSProgressIndicatorStyle, NSTextAlignment, NSTextField,
    NSView, NSViewController,
};
use objc2_foundation::{NSObjectProtocol, NSString};
use parabolic_core::translation;

#[derive(Debug)]
pub struct Ivars {
    subtitle: String,
}

define_class!(
    #[unsafe(super = NSViewController)]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    #[derive(Debug)]
    pub struct LoadingViewController;

    unsafe impl NSObjectProtocol for LoadingViewController {}

    impl LoadingViewController {
        #[unsafe(method(loadView))]
        fn load_view(&self) {
            let heading = NSTextField::labelWithString(
                &NSString::from_str(&translation::_g("Please Wait")),
                self.mtm(),
            );
            heading.setFont(Some(&NSFont::boldSystemFontOfSize(15.0)));
            let subtitle = NSTextField::wrappingLabelWithString(
                &NSString::from_str(&self.ivars().subtitle),
                self.mtm(),
            );
            subtitle.setAlignment(NSTextAlignment::Center);
            subtitle.setTextColor(Some(&NSColor::secondaryLabelColor()));
            let spinner = NSProgressIndicator::new(self.mtm());
            spinner.setStyle(NSProgressIndicatorStyle::Spinning);
            unsafe { spinner.startAnimation(None) };
            let view = NSView::new(self.mtm());
            for subview in [&*heading as &NSView, &spinner, &subtitle] {
                subview.setTranslatesAutoresizingMaskIntoConstraints(false);
                view.addSubview(subview);
            }
            for constraint in [
                view.widthAnchor().constraintEqualToConstant(260.0),
                heading
                    .topAnchor()
                    .constraintEqualToAnchor_constant(&view.topAnchor(), 20.0),
                heading
                    .centerXAnchor()
                    .constraintEqualToAnchor(&view.centerXAnchor()),
                spinner.widthAnchor().constraintEqualToConstant(32.0),
                spinner.heightAnchor().constraintEqualToConstant(32.0),
                spinner
                    .topAnchor()
                    .constraintEqualToAnchor_constant(&heading.bottomAnchor(), 12.0),
                spinner
                    .centerXAnchor()
                    .constraintEqualToAnchor(&view.centerXAnchor()),
                subtitle
                    .topAnchor()
                    .constraintEqualToAnchor_constant(&spinner.bottomAnchor(), 12.0),
                subtitle
                    .leadingAnchor()
                    .constraintEqualToAnchor_constant(&view.leadingAnchor(), 20.0),
                subtitle
                    .trailingAnchor()
                    .constraintEqualToAnchor_constant(&view.trailingAnchor(), -20.0),
                subtitle
                    .bottomAnchor()
                    .constraintEqualToAnchor_constant(&view.bottomAnchor(), -20.0),
            ] {
                constraint.setActive(true);
            }
            self.setView(&view);
        }
    }
);

impl LoadingViewController {
    pub fn new(subtitle: impl Into<String>, mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Ivars {
            subtitle: subtitle.into(),
        });
        unsafe { msg_send![super(this), init] }
    }
}

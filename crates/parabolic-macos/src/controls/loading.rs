use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, rc::Retained,
    runtime::AnyObject, sel,
};
use objc2_app_kit::{
    NSButton, NSColor, NSFont, NSFontWeightRegular, NSImage, NSImageSymbolConfiguration,
    NSImageView, NSModalResponseCancel, NSProgressIndicator, NSProgressIndicatorStyle, NSTextField,
    NSView, NSViewController,
};
use objc2_foundation::{NSObjectProtocol, NSString, ns_string};
use parabolic_core::translation;

#[derive(Debug)]
pub struct Ivars {
    cancellable: bool,
    description: String,
    indicator: Retained<NSProgressIndicator>,
    symbol: &'static NSString,
    title: String,
}

define_class!(
    #[unsafe(super = NSViewController)]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    #[derive(Debug)]
    pub struct LoadingViewController;

    unsafe impl NSObjectProtocol for LoadingViewController {}

    impl LoadingViewController {
        #[unsafe(method(cancel:))]
        fn cancel(&self, _sender: &NSButton) {
            if let Some(sheet) = self.view().window()
                && let Some(parent) = sheet.sheetParent()
            {
                parent.endSheet_returnCode(&sheet, NSModalResponseCancel);
            }
        }

        #[unsafe(method(loadView))]
        fn load_view(&self) {
            let target: &AnyObject = self;
            let icon = NSImageView::imageViewWithImage(
                &NSImage::imageWithSystemSymbolName_accessibilityDescription(
                    self.ivars().symbol,
                    None,
                )
                .unwrap_or_default(),
                self.mtm(),
            );
            icon.setContentTintColor(Some(&NSColor::secondaryLabelColor()));
            icon.setSymbolConfiguration(Some(
                &NSImageSymbolConfiguration::configurationWithPointSize_weight(40.0, unsafe {
                    NSFontWeightRegular
                }),
            ));
            let title = NSTextField::wrappingLabelWithString(
                &NSString::from_str(&self.ivars().title),
                self.mtm(),
            );
            title.setFont(Some(&NSFont::systemFontOfSize(NSFont::systemFontSize())));
            let description = NSTextField::wrappingLabelWithString(
                &NSString::from_str(&self.ivars().description),
                self.mtm(),
            );
            description.setFont(Some(&NSFont::systemFontOfSize(
                NSFont::smallSystemFontSize(),
            )));
            let indicator = &self.ivars().indicator;
            unsafe { indicator.startAnimation(None) };
            let view = NSView::new(self.mtm());
            for subview in [&*icon as &NSView, &title, indicator, &description] {
                subview.setTranslatesAutoresizingMaskIntoConstraints(false);
                view.addSubview(subview);
            }
            for constraint in [
                view.widthAnchor().constraintEqualToConstant(470.0),
                icon.widthAnchor().constraintEqualToConstant(52.0),
                icon.heightAnchor().constraintEqualToConstant(52.0),
                icon.topAnchor()
                    .constraintEqualToAnchor_constant(&view.topAnchor(), 24.0),
                icon.leadingAnchor()
                    .constraintEqualToAnchor_constant(&view.leadingAnchor(), 24.0),
                title
                    .topAnchor()
                    .constraintEqualToAnchor_constant(&view.topAnchor(), 30.0),
                title
                    .leadingAnchor()
                    .constraintEqualToAnchor_constant(&icon.trailingAnchor(), 16.0),
                title
                    .trailingAnchor()
                    .constraintEqualToAnchor_constant(&view.trailingAnchor(), -20.0),
                indicator
                    .centerYAnchor()
                    .constraintEqualToAnchor_constant(&title.bottomAnchor(), 31.0),
                indicator
                    .leadingAnchor()
                    .constraintEqualToAnchor(&title.leadingAnchor()),
                indicator
                    .trailingAnchor()
                    .constraintEqualToAnchor(&title.trailingAnchor()),
                description
                    .topAnchor()
                    .constraintEqualToAnchor_constant(&indicator.centerYAnchor(), 15.0),
                description
                    .leadingAnchor()
                    .constraintEqualToAnchor(&title.leadingAnchor()),
                description
                    .trailingAnchor()
                    .constraintEqualToAnchor(&title.trailingAnchor()),
            ] {
                constraint.setActive(true);
            }
            if self.ivars().cancellable {
                let cancel_button = unsafe {
                    NSButton::buttonWithTitle_target_action(
                        &NSString::from_str(&translation::_g("Cancel")),
                        Some(target),
                        Some(sel!(cancel:)),
                        self.mtm(),
                    )
                };
                cancel_button.setKeyEquivalent(ns_string!("\u{1b}"));
                cancel_button.setTranslatesAutoresizingMaskIntoConstraints(false);
                view.addSubview(&cancel_button);
                for constraint in [
                    cancel_button
                        .topAnchor()
                        .constraintEqualToAnchor_constant(&description.bottomAnchor(), 20.0),
                    cancel_button
                        .trailingAnchor()
                        .constraintEqualToAnchor(&title.trailingAnchor()),
                    cancel_button
                        .bottomAnchor()
                        .constraintEqualToAnchor_constant(&view.bottomAnchor(), -20.0),
                ] {
                    constraint.setActive(true);
                }
            } else {
                description
                    .bottomAnchor()
                    .constraintEqualToAnchor_constant(&view.bottomAnchor(), -32.0)
                    .setActive(true);
            }
            self.setView(&view);
        }
    }
);

impl LoadingViewController {
    pub fn new(
        symbol: &'static NSString,
        title: impl Into<String>,
        description: impl Into<String>,
        cancellable: bool,
        mtm: MainThreadMarker,
    ) -> Retained<Self> {
        let indicator = NSProgressIndicator::new(mtm);
        indicator.setStyle(NSProgressIndicatorStyle::Bar);
        indicator.setMaxValue(100.0);
        let this = Self::alloc(mtm).set_ivars(Ivars {
            cancellable,
            description: description.into(),
            indicator,
            symbol,
            title: title.into(),
        });
        unsafe { msg_send![super(this), init] }
    }

    pub fn set_value(&self, value: f64) {
        self.ivars().indicator.setIndeterminate(false);
        self.ivars().indicator.setDoubleValue(value);
    }
}

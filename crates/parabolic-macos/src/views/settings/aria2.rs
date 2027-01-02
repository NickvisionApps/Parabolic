use crate::{
    controls::{
        error::ErrorAlert,
        number::NumberControl,
        settings::{SettingsDialogControllerRow, settings_view},
    },
    helpers::traits::NSButtonExt,
};
use objc2::{DefinedClass, MainThreadOnly, define_class, msg_send, rc::Retained, sel};
use objc2_app_kit::{
    NSApplication, NSButton, NSControlStateValueOn, NSStackView, NSTextField, NSView,
    NSViewController,
};
use objc2_foundation::{MainThreadMarker, NSArray, NSEdgeInsets, NSObjectProtocol, NSString};
use parabolic_core::{aria2, config::Configure, translation};
use std::cell::OnceCell;

#[derive(Debug, Default)]
pub struct Ivars {
    max_connections_control: OnceCell<Retained<NumberControl>>,
    min_split_size_control: OnceCell<Retained<NumberControl>>,
}

define_class!(
    #[unsafe(super = NSViewController)]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    #[derive(Debug)]
    pub struct Aria2ViewController;

    unsafe impl NSObjectProtocol for Aria2ViewController {}

    impl Aria2ViewController {
        #[unsafe(method(loadView))]
        fn load_view(&self) {
            match aria2::Options::load() {
                Ok(options) => {
                    let use_aria_checkbox = NSButton::checkbox(
                        &translation::_g("Use aria2c"),
                        options.use_aria(),
                        self,
                        sel!(useAriaChanged:),
                        self.mtm(),
                    );
                    let max_connections_control =
                        self.ivars().max_connections_control.get_or_init(|| {
                            NumberControl::new(
                                options.max_connections_per_server(),
                                aria2::MAX_CONNECTIONS_RANGE,
                                1,
                                90.0,
                                self,
                                sel!(maxConnectionsChanged:),
                                self.mtm(),
                            )
                        });
                    let min_split_size_control =
                        self.ivars().min_split_size_control.get_or_init(|| {
                            NumberControl::new(
                                options.min_split_size(),
                                aria2::MIN_SPLIT_SIZE_RANGE,
                                1,
                                90.0,
                                self,
                                sel!(minSplitSizeChanged:),
                                self.mtm(),
                            )
                        });
                    max_connections_control.set_enabled(options.use_aria());
                    min_split_size_control.set_enabled(options.use_aria());
                    let max_connections_label = NSTextField::labelWithString(
                        &NSString::from_str(&translation::_g("Max Connections per Server:")),
                        self.mtm(),
                    );
                    let min_split_size_label = NSTextField::labelWithString(
                        &NSString::from_str(&translation::_g("Minimum Split Size (MiB):")),
                        self.mtm(),
                    );
                    let label_width = max_connections_label
                        .intrinsicContentSize()
                        .width
                        .max(min_split_size_label.intrinsicContentSize().width);
                    max_connections_label
                        .widthAnchor()
                        .constraintEqualToConstant(label_width)
                        .setActive(true);
                    let max_connections_row = NSStackView::stackViewWithViews(
                        &NSArray::from_slice(&[
                            &*max_connections_label as &NSView,
                            max_connections_control,
                        ]),
                        self.mtm(),
                    );
                    max_connections_row.setEdgeInsets(NSEdgeInsets {
                        bottom: 0.0,
                        left: 22.0,
                        right: 0.0,
                        top: 0.0,
                    });
                    min_split_size_label
                        .widthAnchor()
                        .constraintEqualToConstant(label_width)
                        .setActive(true);
                    let min_split_size_row = NSStackView::stackViewWithViews(
                        &NSArray::from_slice(&[
                            &*min_split_size_label as &NSView,
                            min_split_size_control,
                        ]),
                        self.mtm(),
                    );
                    min_split_size_row.setEdgeInsets(NSEdgeInsets {
                        bottom: 0.0,
                        left: 22.0,
                        right: 0.0,
                        top: 0.0,
                    });
                    self.setView(&settings_view(
                        &[
                            SettingsDialogControllerRow::new(
                                &use_aria_checkbox,
                                None,
                                Some(translation::_g(
                                    "Download with aria2c, which can be faster in some regions.",
                                )),
                            ),
                            SettingsDialogControllerRow::new(
                                &max_connections_row,
                                None,
                                Some(translation::_g(
                                    "The most connections opened to one server at once.",
                                )),
                            ),
                            SettingsDialogControllerRow::new(
                                &min_split_size_row,
                                None,
                                Some(translation::_g(
                                    "Files smaller than twice this size are not split.",
                                )),
                            ),
                        ],
                        None,
                        self.mtm(),
                    ));
                }
                Err(error) => {
                    ErrorAlert::new(&error, self.mtm()).run(
                        NSApplication::sharedApplication(self.mtm())
                            .mainWindow()
                            .as_deref(),
                    );
                    self.setView(&settings_view(&[], None, self.mtm()));
                }
            }
        }

        #[unsafe(method(maxConnectionsChanged:))]
        fn on_max_connections_changed(&self, sender: &NumberControl) {
            if let Err(error) = aria2::Options::configure(|options| {
                options.set_max_connections_per_server(sender.value());
            }) {
                ErrorAlert::new(&error, self.mtm()).run(self.view().window().as_deref());
            }
        }

        #[unsafe(method(minSplitSizeChanged:))]
        fn on_min_split_size_changed(&self, sender: &NumberControl) {
            if let Err(error) =
                aria2::Options::configure(|options| options.set_min_split_size(sender.value()))
            {
                ErrorAlert::new(&error, self.mtm()).run(self.view().window().as_deref());
            }
        }

        #[unsafe(method(useAriaChanged:))]
        fn on_use_aria_changed(&self, sender: &NSButton) {
            let enabled = sender.state() == NSControlStateValueOn;
            if let Some(control) = self.ivars().max_connections_control.get() {
                control.set_enabled(enabled);
            }
            if let Some(control) = self.ivars().min_split_size_control.get() {
                control.set_enabled(enabled);
            }
            if let Err(error) = aria2::Options::configure(|options| options.set_use_aria(enabled)) {
                ErrorAlert::new(&error, self.mtm()).run(self.view().window().as_deref());
            }
        }
    }
);

impl Aria2ViewController {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Ivars::default());
        unsafe { msg_send![super(this), init] }
    }
}

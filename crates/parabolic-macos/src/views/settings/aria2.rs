use crate::{
    controls::{
        number_control::NumberControl,
        settings::{SettingsDialogControllerRow, settings_view},
    },
    error,
};
use objc2::{
    DefinedClass, MainThreadOnly, define_class, msg_send, rc::Retained, runtime::AnyObject, sel,
};
use objc2_app_kit::{
    NSButton, NSControlStateValueOff, NSControlStateValueOn, NSStackView, NSTextField, NSView,
    NSViewController,
};
use objc2_foundation::{MainThreadMarker, NSArray, NSEdgeInsets, NSObjectProtocol, NSString};
use parabolic_core::{config, translation};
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
            let target: &AnyObject = self;
            match config::aria2_options() {
                Ok(options) => {
                    let use_aria_checkbox = unsafe {
                        NSButton::checkboxWithTitle_target_action(
                            &NSString::from_str(&translation::_g("Use aria2c")),
                            Some(target),
                            Some(sel!(useAriaChanged:)),
                            self.mtm(),
                        )
                    };
                    use_aria_checkbox.setState(if options.use_aria() {
                        NSControlStateValueOn
                    } else {
                        NSControlStateValueOff
                    });
                    let max_connections_control =
                        self.ivars().max_connections_control.get_or_init(|| {
                            NumberControl::new(
                                options.max_connections_per_server(),
                                1..=16,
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
                                1..=1024,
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
                    let [max_connections_row, min_split_size_row] = [
                        (&max_connections_label, max_connections_control),
                        (&min_split_size_label, min_split_size_control),
                    ]
                    .map(|(label, control)| {
                        label
                            .widthAnchor()
                            .constraintEqualToConstant(label_width)
                            .setActive(true);
                        let row = NSStackView::stackViewWithViews(
                            &NSArray::from_slice(&[label as &NSView, control]),
                            self.mtm(),
                        );
                        row.setEdgeInsets(NSEdgeInsets {
                            bottom: 0.0,
                            left: 22.0,
                            right: 0.0,
                            top: 0.0,
                        });
                        row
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
                    ))
                }
                Err(error) => {
                    error::show_error_alert(error.to_string(), self.mtm());
                    self.setView(&settings_view(&[], None, self.mtm()))
                }
            }
        }

        #[unsafe(method(maxConnectionsChanged:))]
        fn max_connections_changed(&self, sender: &NumberControl) {
            match config::aria2_options() {
                Ok(mut options) => {
                    options.set_max_connections_per_server(sender.value());
                    if let Err(error) = config::set_aria2_options(options) {
                        error::show_error_alert(error.to_string(), self.mtm());
                    }
                }
                Err(error) => {
                    error::show_error_alert(error.to_string(), self.mtm());
                }
            };
        }

        #[unsafe(method(minSplitSizeChanged:))]
        fn min_split_size_changed(&self, sender: &NumberControl) {
            match config::aria2_options() {
                Ok(mut options) => {
                    options.set_min_split_size(sender.value());
                    if let Err(error) = config::set_aria2_options(options) {
                        error::show_error_alert(error.to_string(), self.mtm());
                    }
                }
                Err(error) => {
                    error::show_error_alert(error.to_string(), self.mtm());
                }
            };
        }

        #[unsafe(method(useAriaChanged:))]
        fn use_aria_changed(&self, sender: &NSButton) {
            for control in [
                self.ivars().max_connections_control.get(),
                self.ivars().min_split_size_control.get(),
            ]
            .into_iter()
            .flatten()
            {
                control.set_enabled(sender.state() == NSControlStateValueOn);
            }
            match config::aria2_options() {
                Ok(mut options) => {
                    options.set_use_aria(sender.state() == NSControlStateValueOn);
                    if let Err(error) = config::set_aria2_options(options) {
                        error::show_error_alert(error.to_string(), self.mtm());
                    }
                }
                Err(error) => {
                    error::show_error_alert(error.to_string(), self.mtm());
                }
            };
        }
    }
);

impl Aria2ViewController {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Ivars::default());
        unsafe { msg_send![super(this), init] }
    }
}

use crate::{
    controls::{
        error::ErrorDialog,
        settings::{ContentAlignment, SettingsCard, SettingsExpander, SettingsLayout},
    },
    helpers::traits::ViewExt,
};
use num_traits::ToPrimitive;
use parabolic_core::{
    aria2,
    config::{self, Configure},
    translation,
};
use windows_reactor::{
    Component, ComponentContext, HorizontalAlignment, NumberBox, NumberBoxSpinButtonPlacementMode,
    View, ViewContext,
};

#[derive(Debug)]
pub enum Aria2ViewMessage {
    DialogClosed,
    MaxConnectionsChanged(Option<f64>),
    MinSplitSizeChanged(Option<f64>),
    UseAriaToggled(bool),
}

#[derive(Debug)]
pub struct Aria2View {
    error: Option<config::Error>,
}

impl Aria2View {
    fn on_dialog_closed(&mut self) {
        self.error = None;
    }

    fn on_max_connections_changed(&mut self, value: Option<f64>) {
        if let Some(value) = value {
            self.error = aria2::Options::configure(|options| {
                options.set_max_connections_per_server(value.round().to_i32().unwrap_or_default());
            })
            .err();
        }
    }

    fn on_min_split_size_changed(&mut self, value: Option<f64>) {
        if let Some(value) = value {
            self.error = aria2::Options::configure(|options| {
                options.set_min_split_size(value.round().to_i32().unwrap_or_default());
            })
            .err();
        }
    }

    fn on_use_aria_toggled(&mut self, value: bool) {
        self.error = aria2::Options::configure(|options| options.set_use_aria(value)).err();
    }
}

impl Component for Aria2View {
    type Input = ContentAlignment;
    type Message = Aria2ViewMessage;

    fn create(_input: &Self::Input, _context: &ComponentContext<Self>) -> Self {
        Self {
            error: aria2::Options::load().err(),
        }
    }

    fn update(&mut self, message: Self::Message, _context: &ComponentContext<Self>) {
        match message {
            Aria2ViewMessage::DialogClosed => self.on_dialog_closed(),
            Aria2ViewMessage::MaxConnectionsChanged(value) => {
                self.on_max_connections_changed(value);
            }
            Aria2ViewMessage::MinSplitSizeChanged(value) => self.on_min_split_size_changed(value),
            Aria2ViewMessage::UseAriaToggled(value) => self.on_use_aria_toggled(value),
        }
    }

    fn view(&self, alignment: &Self::Input, context: &mut ViewContext<Self>) -> View {
        let options = aria2::Options::load().unwrap_or_default();
        View::from(
            SettingsLayout::new()
                .title(translation::_g("aria2"))
                .cards([View::from(
                    SettingsExpander::new()
                        .content_alignment(*alignment)
                        .header(translation::_g("Use aria2c"))
                        .description(translation::_g(
                            "Download with aria2c, which can be faster in some regions.",
                        ))
                        .is_expanded(options.use_aria())
                        .toggle(
                            options.use_aria(),
                            context.callback(Aria2ViewMessage::UseAriaToggled),
                        )
                        .items([
                            SettingsCard::new()
                                .header(translation::_g("Max Connections per Server"))
                                .description(translation::_g(
                                    "The most connections opened to one server at once.",
                                ))
                                .content_alignment(*alignment)
                                .content(
                                    NumberBox::new()
                                        .width(140.0)
                                        .horizontal_alignment(HorizontalAlignment::Left)
                                        .automation_name(translation::_g(
                                            "Max Connections per Server",
                                        ))
                                        .is_enabled(options.use_aria())
                                        .spin_button_placement_mode(
                                            NumberBoxSpinButtonPlacementMode::Inline,
                                        )
                                        .minimum(f64::from(*aria2::MAX_CONNECTIONS_RANGE.start()))
                                        .maximum(f64::from(*aria2::MAX_CONNECTIONS_RANGE.end()))
                                        .small_change(1.0)
                                        .value(f64::from(options.max_connections_per_server()))
                                        .on_value_changed(
                                            context
                                                .callback(Aria2ViewMessage::MaxConnectionsChanged),
                                        ),
                                )
                                .is_enabled(options.use_aria()),
                            SettingsCard::new()
                                .header(translation::_g("Minimum Split Size (MiB)"))
                                .description(translation::_g(
                                    "Files smaller than twice this size are not split.",
                                ))
                                .content_alignment(*alignment)
                                .content(
                                    NumberBox::new()
                                        .width(140.0)
                                        .horizontal_alignment(HorizontalAlignment::Left)
                                        .automation_name(translation::_g(
                                            "Minimum Split Size (MiB)",
                                        ))
                                        .is_enabled(options.use_aria())
                                        .spin_button_placement_mode(
                                            NumberBoxSpinButtonPlacementMode::Inline,
                                        )
                                        .minimum(f64::from(*aria2::MIN_SPLIT_SIZE_RANGE.start()))
                                        .maximum(f64::from(*aria2::MIN_SPLIT_SIZE_RANGE.end()))
                                        .small_change(1.0)
                                        .value(f64::from(options.min_split_size()))
                                        .on_value_changed(
                                            context.callback(Aria2ViewMessage::MinSplitSizeChanged),
                                        ),
                                )
                                .is_enabled(options.use_aria()),
                        ]),
                )]),
        )
        .error_dialog(
            ErrorDialog::new()
                .error(self.error.as_ref())
                .on_closed(context.callback(|_| Aria2ViewMessage::DialogClosed)),
        )
    }
}

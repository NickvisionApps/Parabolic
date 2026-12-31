use crate::controls::{
    error::ErrorDialog,
    settings::{ContentAlignment, SettingsCard, SettingsExpander, SettingsLayout},
};
use parabolic_core::{config, translation};
use windows_reactor::{
    Component, ComponentContext, ContentDialogExt, HorizontalAlignment, NumberBox,
    NumberBoxSpinButtonPlacementMode, View, ViewContext,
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
    error: Option<String>,
}

impl Aria2View {
    fn on_dialog_closed(&mut self) {
        self.error = None;
    }

    fn on_max_connections_changed(&mut self, value: Option<f64>) {
        if let Some(value) = value {
            self.error = config::aria2_options()
                .and_then(|mut options| {
                    options.set_max_connections_per_server(value as i32);
                    config::set_aria2_options(options)
                })
                .err()
                .map(|error| error.to_string());
        }
    }

    fn on_min_split_size_changed(&mut self, value: Option<f64>) {
        if let Some(value) = value {
            self.error = config::aria2_options()
                .and_then(|mut options| {
                    options.set_min_split_size(value as i32);
                    config::set_aria2_options(options)
                })
                .err()
                .map(|error| error.to_string());
        }
    }

    fn on_use_aria_toggled(&mut self, value: bool) {
        self.error = config::aria2_options()
            .and_then(|mut options| {
                options.set_use_aria(value);
                config::set_aria2_options(options)
            })
            .err()
            .map(|error| error.to_string());
    }
}

impl Component for Aria2View {
    type Input = ContentAlignment;
    type Message = Aria2ViewMessage;

    fn create(_input: &Self::Input, _context: &ComponentContext<Self>) -> Self {
        Self {
            error: config::aria2_options().err().map(|error| error.to_string()),
        }
    }

    fn update(&mut self, message: Self::Message, _context: &ComponentContext<Self>) {
        match message {
            Aria2ViewMessage::DialogClosed => self.on_dialog_closed(),
            Aria2ViewMessage::MaxConnectionsChanged(value) => {
                self.on_max_connections_changed(value)
            }
            Aria2ViewMessage::MinSplitSizeChanged(value) => self.on_min_split_size_changed(value),
            Aria2ViewMessage::UseAriaToggled(value) => self.on_use_aria_toggled(value),
        }
    }

    fn view(&self, alignment: &Self::Input, context: &mut ViewContext<Self>) -> View {
        let options = config::aria2_options().unwrap_or_default();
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
                                        .minimum(1.0)
                                        .maximum(16.0)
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
                                        .minimum(1.0)
                                        .maximum(1024.0)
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
        .content_dialog(
            ErrorDialog::new()
                .error(self.error.clone())
                .on_closed(context.callback(|_| Aria2ViewMessage::DialogClosed))
                .into(),
        )
    }
}
